<script lang="ts">
import { defineComponent } from 'vue'
import { useTable } from '@/hooks/common/table'
import { useSystemManagement } from 'modules/SystemManagement/store'
import { NSpace, NTag, NButton, NPopconfirm, NDrawer } from 'naive-ui'
import RoleGroupOperateModal from './role-group-operate-modal.vue'
import RoleGroupUserOperateModal from './role-group-user-operate-modal.vue'
import { useDictTag } from '@/hooks/common/dictTag'

type OperateGroupDrawerProps = {
  rowData?: SystemManagement.Role.RoleItem
}

export default defineComponent({
  name: 'OperateGroupDrawer'
})
</script>

<script setup lang="ts">
const props = defineProps<OperateGroupDrawerProps>()
const useSystemManagementStore = useSystemManagement()
const visible = defineModel<boolean>('visible', {
  default: false
})
const { rowData } = toRefs(props)
const checkedRowKeys = ref<string[]>([])

const { columns, columnChecks, data, loading, getData, pagination, searchParams } = useTable({
  apiFn: useSystemManagementStore.getSystemByRoleGroupList,
  apiParams: {
    current: 1,
    size: 10,
    roleID: null
  },
  showTotal: true,
  immediate: false,
  columns: () => [
    {
      key: 'experimentResponsiblePersons',
      title: '项目人员',
      width: 120,
      align: 'center'
    },
    {
      key: 'projectGroup',
      title: '项目组别',
      width: 60,
      align: 'center',
      render: (row: CrystalProject.ProjectControl.ProjectControlList) => {
        return useDictTag('xmzb', row.projectGroup, true)
      }
    },
    {
      key: 'active',
      title: '操作',
      width: 100,
      align: 'center',
      fixed: 'right',
      render: (row: SystemManagement.User.RoleGroupItem) => {
        return h(
          NSpace,
          {
            justify: 'center'
          },
          {
            default: () => [
              h(
                NButton,
                {
                  size: 'small',
                  type: 'warning',
                  ghost: true,
                  onClick: () => {
                    editingData.value = { ...row }
                    visibleRoleUserModal.value = true
                  }
                },
                {
                  default: () => '关联人员'
                }
              ),
              h(
                NPopconfirm,
                {
                  onPositiveClick: () => handleBatchDelete(row)
                },
                {
                  default: () => '确认删除吗？',
                  trigger: () => h(
                    NButton,
                    {
                      size: 'small',
                      type: 'error',
                      ghost: true
                    },
                    {
                      default: () => '删除'
                    }
                  )
                }
              )
            ]
          }
        )
      }
    }
  ]
})

const visibleRoleUserModal = ref(false)
const operateType = ref<SystemManagement.Role.RoleOperateType>('add')
const editingData: Ref<SystemManagement.User.RoleGroupItem | undefined> = ref(undefined)

const visibleModal = ref(false)
const handleAdd = () => {
  visibleModal.value = true
}

const handleBatchDelete = async(row: SystemManagement.User.RoleGroupItem) => {
  await useSystemManagementStore.delSystemByRoleGroupItem({
    roleId: rowData.value?.roleId as number,
    projectGroup: row.projectGroup
  })
  getData()
}

watch(visible, async(newValue) => {
  if (newValue && props?.rowData) {
    searchParams.roleID = props?.rowData.roleId
    await getData()
  }
})

watch(pagination, async() => {
  console.log(pagination)
})

</script>
<template>
  <NDrawer
    v-model:show="visible"
    :width="'60%'"
  >
    <NDrawerContent
      title="角色项目组配置"
      closable
    >
      <template #default>
        <div class="h-full flex flex-col">
          <AdvancedTable
            v-model:columns="columnChecks"
            class="flex-1 p-y-12px"
            :is-delete-btn="false"
            :loading="loading"
            add-btn-text="新建项目组"
            @add="handleAdd"
            @refresh="getData"
          />
          <NDataTable
            v-model:checked-row-keys="checkedRowKeys"
            :columns="columns"
            :data="data"
            size="small"
            :flex-height="true"
            :remote="true"
            :scroll-x="640"
            :loading="loading"
            :pagination="pagination"
            :row-key="(item) => item.id"
            class="sm:h-full"
          />
        </div>
      </template>
    </NDrawerContent>
    <!-- 新建/修改角色 -->
    <RoleGroupOperateModal
      v-model:visible="visibleModal"
      :operate-type="operateType"
      :row-data="editingData"
      :role-id="rowData?.roleId"
      @submitted="getData"
    />
    <RoleGroupUserOperateModal
      v-model:visible="visibleRoleUserModal"
      :row-data="editingData"
      @submitted="getData"
    />
  </NDrawer>
</template>
