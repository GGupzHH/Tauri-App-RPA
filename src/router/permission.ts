import router from './index'
import NProgress from 'nprogress'
import Cookie from 'js-cookie'
import 'nprogress/nprogress.css'
import { useAccount } from 'modules/Account/store'
import { useSystemManagement } from 'modules/SystemManagement/store'
// import { useCrystalProject } from '@/modules/CrystalProject/store'
NProgress.configure({
  showSpinner: false
})

const allowlist = [
  'Login',
  '403',
  '404',
  '500'
]

router.beforeEach(async(to, from, next) => {
  NProgress.start()
  
  if (
    allowlist.find(
      name => to.name === name
    )
  ) {
    next()
    return
  }

  next()

})

router.afterEach((to) => {
  NProgress.done()
})
