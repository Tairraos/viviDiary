import { mount } from 'svelte'
import './app.css'
import App from './lib/ui/App.svelte'

const target = document.getElementById('app')
if (!target) throw new Error('挂载点 #app 不存在')

export default mount(App, { target })
