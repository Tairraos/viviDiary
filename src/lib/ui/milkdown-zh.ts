// Crepe 的界面文案本地化 + 本项目实际启用的特性开关。
//
// 为什么单独一个文件：这些是「编辑器作为产品长什么样」的决定，散在组件里会被误当成实现细节改掉。
// 文案全部给中文；Crepe 没有导出图标常量，所以这里只写 label，
// 缺的 icon 字段由它内部的 `config?.x?.icon ?? 默认图标` 兜底（类型上 icon 是必填，故用 as 收口）。

import { CrepeFeature, type CrepeConfig } from '@milkdown/crepe'

type FeatureConfigs = NonNullable<CrepeConfig['featureConfigs']>
type BlockEditConfig = NonNullable<FeatureConfigs[CrepeFeature.BlockEdit]>

/**
 * 启用哪些特性。
 * - ImageBlock 关：正文不允许插图（验收 V7），粘贴图片在外层转附件。
 * - Table 关：产品上不要表格（工具栏也不给插入入口）。
 * - LaTeX 关：不要数学公式（`/` 弹窗里那一项也随之消失）。
 * - Toolbar 关：选中文字不再弹气泡工具栏。格式全在编辑器上方那条固定工具栏里，
 *   一选字就在光标旁边冒出一排按钮，会盖住正在读的那几行。
 */
export const CREPE_FEATURES: NonNullable<CrepeConfig['features']> = {
  [CrepeFeature.Toolbar]: false,
  [CrepeFeature.ImageBlock]: false,
  [CrepeFeature.Table]: false,
  [CrepeFeature.Latex]: false,
}

/** `/` 弹窗（block-edit 的斜杠菜单）三级分组与条目标题 */
const BLOCK_EDIT_ZH = {
  textGroup: {
    label: '文本',
    text: { label: '正文' },
    h1: { label: '标题 1' },
    h2: { label: '标题 2' },
    h3: { label: '标题 3' },
    h4: { label: '标题 4' },
    h5: { label: '标题 5' },
    h6: { label: '标题 6' },
    quote: { label: '引用' },
    divider: { label: '分隔线' },
  },
  listGroup: {
    label: '列表',
    bulletList: { label: '无序列表' },
    orderedList: { label: '有序列表' },
    taskList: { label: '任务列表' },
  },
  advancedGroup: {
    label: '高级',
    codeBlock: { label: '代码块' },
    image: { label: '图片' },
    table: { label: '表格' },
    math: { label: '数学公式' },
  },
} as unknown as BlockEditConfig

export const CREPE_FEATURE_CONFIGS: FeatureConfigs = {
  // 空段落里的灰字提示
  [CrepeFeature.Placeholder]: { text: '开始写今天的日记…' },
  // 选中文字后点链接按钮，浮层里的输入框
  [CrepeFeature.LinkTooltip]: { inputPlaceholder: '粘贴链接' },
  // 代码块的语言选择器
  [CrepeFeature.CodeMirror]: {
    searchPlaceholder: '搜索语言',
    noResultText: '没有匹配的语言',
    copyText: '复制',
    previewToggleText: (previewOnly: boolean) => (previewOnly ? '编辑' : '隐藏'),
  },
  [CrepeFeature.BlockEdit]: BLOCK_EDIT_ZH,
}
