/* global
*/
import { Comment, defineAsyncComponent } from 'vue'
const Layout = () => import('comps/Layout/index.vue')
const CustomLayout = () => import('comps/Layout/customLayout.vue')
import { RouteRecordRaw } from 'vue-router'

/**
 * 为渲染菜单添加的测试路由
 * 若含有 children 路由，则需要将 redirect 设置为 children[0] 的 path 路径
 */


const routes: Array<RouteRecordRaw> = [
  {
    path: '/',
    component: Layout,
    redirect: '/data-base',
    children: [
      {
        path: 'login',
        name: 'Login',
        meta: {
          title: '登录'
        },
        component: () => import('@/modules/Account/pages/login.vue')
      },
      {
        path: '/data-base',
        name: 'DataBase',
        meta: {
          title: '首页'
        },
        component: () => import('@/modules/Home/page/home.vue')
      },
      {
        path: '/report-page',
        name: 'ReportPage',
        meta: {
          title: '数据库测试页'
        },
        component: () => import('@/modules/Home/page/report-page.vue')
      },

    ]
  },
  {
    path: '/403',
    name: '403',
    component: () => import('@/components/ExceptionHandling/403.vue')
  },
  {
    path: '/500',
    name: '500',
    component: () => import('@/components/ExceptionHandling/500.vue')
  },
  {
    path: '/:pathMatch(.*)*',
    name: '404',
    component: () => import('@/components/ExceptionHandling/404.vue')
  }
]

export default routes
