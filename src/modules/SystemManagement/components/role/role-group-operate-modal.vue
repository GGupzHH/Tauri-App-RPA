<script lang="ts">
import { defineComponent } from 'vue'
import { useSystemManagement } from 'modules/SystemManagement/store'
import type { FormInst } from 'naive-ui'
import { useDictTagList } from '@/hooks/common/dictTag'

type RoleGroupOperateModalProps = {
  /** the type of operation */
  operateType: SystemManagement.User.UserOperateType
  rowData?: SystemManagement.User.RoleGroupItem
  roleId?: number
}

type RoleOperateModalEmits = {
  (e: 'submitted'): void
}
export default defineComponent({
  name: 'RoleOperateModal'
})
</script>

<script setup lang="ts">
const props = defineProps<RoleGroupOperateModalProps>()
const emit = defineEmits<RoleOperateModalEmits>()
const useSystemManagementStore = useSystemManagement()
const formRoleRef = ref<FormInst | null>(null)
const visible = defineModel<boolean>('visible', {
  default: false
})

const title = computed(() => {
  const titles: Record<SystemManagement.Role.RoleOperateType, string> = {
    add: '新增项目组',
    edit: '编辑项目组'
  }
  return titles[props.operateType]
})

function closeDrawer() {
  visible.value = false
}

const model: SystemManagement.User.UpadteByRoleGroupItem = reactive(createDefaultModel())

function createDefaultModel(): SystemManagement.User.UpadteByRoleGroupItem {
  return {
    roleId: props.roleId as number,
    projectGroups: []
  }
}

const rules: Record<
  Extract<
    keyof SystemManagement.User.UpadteByRoleGroupItem,
    'projectGroups'
  >,
  NaiveUI.FormRule
> = {
  projectGroups: {
    required: true,
    trigger: ['change', 'blur'],
    type: 'array',
    message: '请选择项目组别'
  }
}

function handleInitModel() {
  Object.assign(model, createDefaultModel())

  if (!props.rowData) return

  if (props.operateType === 'edit') {
    Object.assign(model, props.rowData, {
      id: props.rowData.roleId,
      projectGroups: props.rowData.projectGroups?.split(',')
    })
  }
}

async function handleSubmit() {
  formRoleRef.value?.validate(async(errors) => {
    if (!errors) {
      if (props.operateType === 'add') {
        console.log(props.roleId)
        await useSystemManagementStore.addSystemByRoleGroupItem({
          roleId: props.roleId as number,
          projectGroups: model.projectGroups && model.projectGroups.join(','),
          experimentResponsiblePersons: ''
        })
      } else {
        await useSystemManagementStore.updateSystemByRoleGroupItem({
          roleId: props.roleId as number,
          projectGroups: model.projectGroups && model.projectGroups.join(','),
          experimentResponsiblePersons: ''
        })
      }
      closeDrawer()
      emit('submitted')
    }
  })
}

watch(visible, () => {
  if (visible.value) {
    handleInitModel()
    console.log(model)
    formRoleRef.value?.restoreValidation()
  }
})
</script>

<template>
  <NModal
    v-model:show="visible"
    :title="title"
    preset="card"
    class="w-800px"
  >
    <NScrollbar class="h-58px pr-20px">
      <NForm
        ref="formRoleRef"
        :model="model"
        :rules="rules"
        label-placement="left"
        :label-width="100"
      >
        <NGrid
          responsive="screen"
          item-responsive
        >
          <NFormItemGi
            span="24 m:24"
            label="项目组别"
            path="projectGroups"
          >
            <NSelect
              v-model:value="model.projectGroups"
              multiple
              :max-tag-count="2"
              :options="useDictTagList('xmzb', true)"
              placeholder="请选择项目组别"
            />
          </NFormItemGi>
        </NGrid>
      </NForm>
    </NScrollbar>
    <template #footer>
      <NSpace
        justify="end"
        :size="16"
      >
        <NButton @click="closeDrawer">取消</NButton>
        <NButton
          type="primary"
          @click="handleSubmit"
        >
          确认
        </NButton>
      </NSpace>
    </template>
  </NModal>
</template>

<style scoped lang="scss"></style>
