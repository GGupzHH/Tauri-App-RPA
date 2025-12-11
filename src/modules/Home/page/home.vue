<!-- ExcelUploader.vue -->
<template>
  <div class="excel-uploader">
    <div 
      class="drop-zone"
      :class="{ 'drag-over': dragOver }"
      @dragover.prevent="handleDragOver"
      @dragleave="handleDragLeave"
      @drop.prevent="handleDrop"
      @click="openFileDialog"
    >
      <div class="upload-icon">
        📊
      </div>
      <p class="upload-text">点击或拖拽Excel文件到此区域</p>
      <p class="upload-hint">支持 .xlsx, .xls, .xlsm 格式</p>
    </div>

    <input
      ref="fileInput"
      type="file"
      accept=".xlsx,.xls,.xlsm"
      @change="handleFileSelect"
      style="display: none;"
    />

    <!-- 文件信息展示 -->
    <div v-if="selectedFile" class="file-info">
      <div class="file-header">
        <span class="file-name">{{ selectedFile.name }}</span>
        <span class="file-size">{{ formatFileSize(selectedFile.size) }}</span>
        <button class="remove-btn" @click="removeFile">×</button>
      </div>
      
      <!-- 解析选项 -->
      <div class="parse-options" v-if="!isParsing && !parsedData">
        <label>
          <input type="checkbox" v-model="parseOptions.hasHeaders" />
          首行为表头
        </label>
        <label>
          <input type="number" v-model="parseOptions.sheetIndex" min="0" />
          工作表索引（从0开始）
        </label>
        <button class="parse-btn" @click="parseExcel">
          解析Excel
        </button>
      </div>

      <!-- 解析状态 -->
      <div v-if="isParsing" class="parsing-status">
        <div class="spinner"></div>
        <span>正在解析Excel文件...</span>
      </div>
    </div>

    <!-- 数据预览 -->
    <div v-if="parsedData && parsedData.length > 0" class="data-preview">
      <h3>数据预览（前 {{ Math.min(parsedData.length, 10) }} 行）</h3>
      <div class="table-container">
        <table>
          <thead v-if="parseOptions.hasHeaders">
            <tr>
              <th v-for="(header, index) in parsedData[0]" :key="index">
                {{ header }}
              </th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="(row, rowIndex) in parsedData.slice(
              parseOptions.hasHeaders ? 1 : 0, 
              Math.min(parsedData.length, parseOptions.hasHeaders ? 11 : 10)
            )" :key="rowIndex">
              <td v-for="(cell, cellIndex) in row" :key="cellIndex">
                {{ cell }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      
      <div class="data-summary">
        <p>共 {{ parsedData.length }} 行数据</p>
        <button class="clear-btn" @click="clearData">清空数据</button>
        <button class="export-btn" @click="exportData">导出JSON</button>
      </div>
    </div>

    <!-- 错误提示 -->
    <div v-if="errorMessage" class="error-message">
      {{ errorMessage }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { invoke } from '@tauri-apps/api/core'

// 定义类型
interface ExcelData {
  data: string[][]
  sheetName: string
  rows: number
  cols: number
}

interface ParseOptions {
  hasHeaders: boolean
  sheetIndex: number
}

// 响应式数据
const fileInput = ref<HTMLInputElement>()
const dragOver = ref(false)
const selectedFile = ref<File | null>(null)
const parsedData = ref<string[][]>([])
const isParsing = ref(false)
const errorMessage = ref('')

const parseOptions = reactive<ParseOptions>({
  hasHeaders: true,
  sheetIndex: 0
})

// 处理文件拖拽
const handleDragOver = (e: DragEvent) => {
  e.preventDefault()
  dragOver.value = true
}

const handleDragLeave = () => {
  dragOver.value = false
}

const handleDrop = async (e: DragEvent) => {
  dragOver.value = false
  const files = e.dataTransfer?.files
  if (files && files.length > 0) {
    await processFile(files[0])
  }
}

// 打开文件选择对话框
const openFileDialog = () => {
  fileInput.value?.click()
}

// 处理文件选择
const handleFileSelect = async (e: Event) => {
  const input = e.target as HTMLInputElement
  if (input.files && input.files.length > 0) {
    await processFile(input.files[0])
  }
}

// 处理文件
const processFile = async (file: File) => {
  // 检查文件类型
  const validExtensions = ['.xlsx', '.xls', '.xlsm']
  const fileExtension = '.' + file.name.split('.').pop()?.toLowerCase()
  
  if (!validExtensions.includes(fileExtension)) {
    errorMessage.value = '请选择有效的Excel文件'
    return
  }

  selectedFile.value = file
  errorMessage.value = ''
  parsedData.value = []

  // 在Tauri中，我们可以直接使用文件路径
  // 如果需要读取文件内容，可以使用File API
  const reader = new FileReader()
  reader.onload = async (e) => {
    const arrayBuffer = e.target?.result as ArrayBuffer
    
    // 对于小文件，可以直接传递ArrayBuffer
    if (arrayBuffer.byteLength < 10 * 1024 * 1024) { // 小于10MB
      await parseExcelFromArrayBuffer(arrayBuffer)
    }
  }
  reader.readAsArrayBuffer(file)
}

// 使用文件路径解析Excel（推荐）
const parseExcel = async () => {
  if (!selectedFile.value) return

  isParsing.value = true
  errorMessage.value = ''

  try {
    // 在Tauri中，我们可以让用户选择文件并获取路径
    const filePath = await open({
      filters: [{
        name: 'Excel',
        extensions: ['xlsx', 'xls', 'xlsm']
      }]
    })

    if (filePath && typeof filePath === 'string') {
      // 调用Rust后端命令
      const result = await invoke<ExcelData>('parse_excel_file', {
        filePath,
        sheetIndex: parseOptions.sheetIndex
      })

      if (result.data && result.data.length > 0) {
        parsedData.value = result.data
      } else {
        errorMessage.value = '文件解析失败或为空'
      }
    }
  } catch (error) {
    errorMessage.value = `解析失败: ${error}`
    console.error('Excel解析错误:', error)
  } finally {
    isParsing.value = false
  }
}

// 使用ArrayBuffer解析Excel（备选方案）
const parseExcelFromArrayBuffer = async (arrayBuffer: ArrayBuffer) => {
  isParsing.value = true
  errorMessage.value = ''

  try {
    // 将ArrayBuffer转换为Uint8Array
    const uint8Array = new Uint8Array(arrayBuffer)
    
    // 调用Rust后端命令
    const result = await invoke<ExcelData>('parse_excel_buffer', {
      buffer: Array.from(uint8Array),
      sheetIndex: parseOptions.sheetIndex
    })

    if (result.data && result.data.length > 0) {
      parsedData.value = result.data
    }
  } catch (error) {
    errorMessage.value = `解析失败: ${error}`
    console.error('Excel解析错误:', error)
  } finally {
    isParsing.value = false
  }
}

// 辅助函数
const formatFileSize = (bytes: number): string => {
  if (bytes === 0) return '0 Bytes'
  const k = 1024
  const sizes = ['Bytes', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

const removeFile = () => {
  selectedFile.value = null
  parsedData.value = []
  errorMessage.value = ''
}

const clearData = () => {
  parsedData.value = []
}

const exportData = () => {
  if (parsedData.value.length === 0) return
  
  const jsonStr = JSON.stringify(parsedData.value, null, 2)
  const blob = new Blob([jsonStr], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  
  const a = document.createElement('a')
  a.href = url
  a.download = `excel_data_${new Date().getTime()}.json`
  document.body.appendChild(a)
  a.click()
  document.body.removeChild(a)
  URL.revokeObjectURL(url)
}
</script>

<style scoped>
.excel-uploader {
  padding: 20px;
  max-width: 800px;
  margin: 0 auto;
}

.drop-zone {
  border: 2px dashed #ccc;
  border-radius: 10px;
  padding: 40px 20px;
  text-align: center;
  cursor: pointer;
  transition: all 0.3s;
  background-color: #f9f9f9;
}

.drop-zone:hover,
.drag-over {
  border-color: #007acc;
  background-color: #f0f8ff;
}

.upload-icon {
  font-size: 48px;
  margin-bottom: 10px;
}

.upload-text {
  font-size: 18px;
  font-weight: 500;
  margin-bottom: 5px;
  color: #333;
}

.upload-hint {
  color: #666;
  font-size: 14px;
}

.file-info {
  margin-top: 20px;
  padding: 15px;
  background-color: #f5f5f5;
  border-radius: 8px;
}

.file-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 10px;
}

.file-name {
  font-weight: 500;
  flex-grow: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-size {
  color: #666;
  margin: 0 10px;
}

.remove-btn {
  background: none;
  border: none;
  font-size: 24px;
  cursor: pointer;
  color: #999;
  padding: 0 5px;
}

.remove-btn:hover {
  color: #ff4444;
}

.parse-options {
  display: flex;
  gap: 15px;
  align-items: center;
  flex-wrap: wrap;
}

.parse-btn {
  background-color: #007acc;
  color: white;
  border: none;
  padding: 8px 16px;
  border-radius: 4px;
  cursor: pointer;
}

.parse-btn:hover {
  background-color: #005fa3;
}

.parsing-status {
  display: flex;
  align-items: center;
  gap: 10px;
}

.spinner {
  width: 20px;
  height: 20px;
  border: 3px solid #f3f3f3;
  border-top: 3px solid #007acc;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

.data-preview {
  margin-top: 20px;
}

.table-container {
  overflow-x: auto;
  max-height: 400px;
  overflow-y: auto;
  border: 1px solid #ddd;
  border-radius: 4px;
}

table {
  width: 100%;
  border-collapse: collapse;
}

th, td {
  border: 1px solid #ddd;
  padding: 8px 12px;
  text-align: left;
  white-space: nowrap;
}

th {
  background-color: #f2f2f2;
  font-weight: 600;
}

tr:nth-child(even) {
  background-color: #f9f9f9;
}

.data-summary {
  margin-top: 15px;
  display: flex;
  align-items: center;
  gap: 15px;
}

.clear-btn,
.export-btn {
  padding: 8px 16px;
  border: none;
  border-radius: 4px;
  cursor: pointer;
}

.clear-btn {
  background-color: #f0f0f0;
  color: #333;
}

.export-btn {
  background-color: #4CAF50;
  color: white;
}

.error-message {
  margin-top: 15px;
  padding: 10px;
  background-color: #ffebee;
  color: #c62828;
  border-radius: 4px;
  border-left: 4px solid #c62828;
}
</style>
