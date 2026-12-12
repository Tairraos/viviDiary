# 前端约定

> 前端只做「显示与输入」。任何需要读写磁盘、压缩图片、算版本的事都在 Rust 侧。

## 1. 状态放在哪

| 状态 | 位置 | 理由 |
|---|---|---|
| 当前日记、草稿正文、脏标记、保存时序 | `runtime/workspace.svelte.ts` | 只有一处能决定「何时写盘」，散开必然出现竞态 |
| 条目列表、冲突副本、跳过计数 | 同上 | 与保存同源 |
| 设置、字体目录、字号 | `runtime/settings.svelte.ts` | 改动即生效，要能立刻写 CSS 变量 |
| 搜索词与命中 | `runtime/search.svelte.ts` | 输入防抖与结果生命周期独立于编辑 |
| 历史（本地快照 + 云端周版本）、面板开关 | `runtime/history.svelte.ts` | 两份来源不同的历史要一起展示；恢复动作只返回 `Entry`，落状态统一在 workspace |
| 未下载文件计数、启动弹窗、下载复查 | `runtime/pending.svelte.ts` | 下载是异步的，复查节奏集中在一处 |
| 窗口显示（首屏就绪后再 show） | `runtime/window.ts` | 与 Tauri 窗口打交道的唯一一处 |
| 提示条 | `runtime/toasts.svelte.ts` | 全局单例 |
| 侧栏折叠、lightbox 下标、面板开关 | 组件内 `$state` | 纯 UI 局部状态，不进 store |

**硬规矩**：一个状态只在一个地方被写。组件通过 store 的方法改状态，不直接给 store 的字段赋值（`settings.panelOpen = true` 这类开关字段除外——它没有不变量）。

## 2. Svelte 5 用法

- 一律 runes（`$state` / `$derived` / `$effect` / `$props`），不用 `export let`、不用 stores API。
- store 用 **class + 私有字段**：`class Workspace { entries = $state([]) }`，模块底部 `export const workspace = new Workspace()`。比工厂函数更好读，也便于 `#private` 保护内部时序。
- `$derived` 只用来算**纯函数结果**（字数、树结构、编辑器 key）。带副作用的逻辑写进方法。
- `$effect` 只用于「必须与外部世界同步」的场景。本项目只有一处：把 Milkdown 实例挂到 DOM 上。**不要用 `$effect` 驱动数据加载**，加载写在 `onMount` 或事件回调里。
- 组件对外只通过 `$props()` 接收数据；需要调方法的（如 `Lightbox.index`）用 `$bindable()`。

## 3. 分层落地

```
ui/        *.svelte                      组件，只调用 runtime 的 store 方法
runtime/   *.svelte.ts                   状态与时序（自动保存、版本触发、轮询）
service/   *.ts                          用例（保存、搜索、附件编排）
repo/      ipc.ts                        唯一的 invoke 调用点
config/    constants.ts                  常量与默认值
types/     models.ts / date.ts           模型与纯函数
```

- `ui` 不得出现 `invoke`、`convertFileSrc`、`join` 路径拼接。
- `service` 只调 `repo`，不持有状态。
- `types` 是纯类型和纯函数，不得 import 任何运行时有副作用的东西。

## 4. Milkdown 集成

- 用 `Crepe`（框架无关），在 `$effect` 里 `new Crepe({ root, defaultValue })` → `await create()`，`return` 时 `destroy()`。
- **重建键**：`${activeId}:${mode}`。换日记或切换所见即所得/源码时整体重建，不做增量 patch——增量同步两个编辑器的光标与选区是纯亏本生意。
- 单一真源是 `workspace.body`。Crepe 的 `markdownUpdated` 回写 body；它自己因程序化写入触发时不回传（`silent` 标记）。
- 关掉 `ImageBlock` 特性：正文不允许插图（验收 V7）。粘贴图片在外层 `onpaste` 里拦截成附件。
- 关掉 `Table` / `Latex` 特性：可视化入口一律不提供（设计如此，见 `docs/exec-plans/tech-debt-tracker.md` 的「设计决策」）。GFM 表格 schema 仍在 preset 里，已有表格照常渲染与往返。
- 主题：`frame.css` 的结构 + `ui/milkdown-theme.css` 用 `!important` 覆盖调色板。覆盖必须带注释说明为什么用 `!important`（Crepe 把变量定义在 `.milkdown` 自身上，父级继承压不过）。

### 4.1 自己加的 schema：下划线

`ui/milkdown-underline.ts` 是第三方 preset 之外的唯一一处自定义 schema。三段拼起来才算完整：

| 段 | 作用 |
|---|---|
| `$mark('underline')` 的 `parseMarkdown` | mdast 的 `u` 节点 → ProseMirror mark |
| 同一 `$mark` 的 `toMarkdown` + `$remark` 里注册的 `toMarkdownExtensions.handlers.u` | ProseMirror mark → `<u>…</u>`。**缺了 handler 会让 `getMarkdown` 直接抛错**，保存整条链路就断在这 |
| `$remark` 里的 `<u>` 配对 | preset 会把内联 `<u>` 解析成**原子 html 节点**（不是纯文本，编辑不了、也不会触发文本切分），所以要在 remark 阶段把「开标签 + 内容 + 闭标签」重组成一个 `u` 节点 |

- 插件必须在 `crepe.create()` **之前** `use()`：schema 在 create 时构建，之后再挂会重建编辑器。
- `$remark` 返回的是 `[optionsCtx, plugin]` **元组**，必须整个展开注入：`use([underlineMark, ...underlineRemark])`。只传 `.plugin` 会让 `ctx.get(options.key)` 抛 `Context "remarkUnderline" not found`。
- 写回格式是 CommonMark 允许的内联 HTML，换任何编辑器都不丢；最坏情况只是在编辑器里看到字面量 `<u>`，正文本身不会丢。

## 5. 格式工具栏的接线

`runtime/format.ts` 只是一张注册表：工具栏喊 `applyFormat('bold')`，`probeFormat()` 回报当前高亮，谁接住由当前编辑器决定。

- **两种编辑器各实现一份 `Formatter`**：`ui/milkdown-format.ts`（走 ProseMirror 命令）、`SourceEditor.svelte` 内部（直接改 Markdown 文本，`<u>`/`</u>` 也在这里配对）。
- 工具栏按钮一律 `mousedown` 时 `preventDefault`：不这么做，点按钮会先让编辑器失焦、选区消失，格式就落空了。
- 高亮靠 `document.selectionchange` 重算，不监听编辑器事件——两种编辑器都会触发它，工具栏不该知道现在是谁。
- **字号 A- / A+ 与字体下拉框不走这张注册表**：它们改的是「这屏内容怎么显示」，属于全局设置而非文档格式，所以直接调 `settings.shrinkFont()/enlargeFont()/setBodyFont()`——换了编辑器、切了日记，字号和字体都该保持不变。
- **5 级字号只动一个变量**：`settings.apply()` 把级别换算成 px 写进 `--font-size-base` 与 `--crepe-base-font-size`，Crepe 的标题/代码/引用都是按基准算 em，所以一处改动全篇等比缩放；`FONT_SIZES` 与 `sizeOfLevel()` 在 `config/constants.ts`，越界由 `clampFontLevel()` 夹回。
- 字体清单来自后端 `list_fonts`（CoreText 枚举 + 字形探针），`settings.allFonts` 会把**当前正文字体**顶到第一位——用户换到没装这个字体的机器时，下拉框不能静默跳到别的选项。
- 布局取舍：格式按钮放在可横向滚动的 `.tools` 里，字体下拉框 `flex: none` 钉在最右。窗口最小 900px、侧栏拉到 480px 时编辑区只剩 ~380px，宁可让按钮滑进滚动区，也不能让「当前字体」被挤到看不见。

## 6. 时序规则

| 动作 | 时机 | 实现位置 |
|---|---|---|
| 落盘 | 编辑停顿 800ms | `workspace.#armAutosave` |
| 强制落盘 | 切日记 / 失焦 / `Cmd+S` | `workspace.flushNow` / `endSession` |
| 版本快照 | 编辑中每 2 分钟（`setInterval`，连续打字不漏） | `workspace.#armSnapshot` |
| 版本快照 | 会话结束（空闲 5 分钟 / 切走 / 失焦） | `workspace.endSession` |
| 外部改动检查 | 每 25 秒查一次 mtime | `runtime/external-watch.ts` |
| 未下载复查 | 下载后每 4 秒扫一次，最多 20 轮 | `pending.#watchDownloads` |
| 搜索 | 输入防抖 180ms | `search.setQuery` |
| 菜单动作 | 原生菜单 → 事件 → `act()`，同动作 300ms 去重 | `runtime/menu.ts` / `App.svelte` |

**版本必须先落盘再拍快照**：快照读的是磁盘文件，脏着拍等于把旧内容存成版本。

**日历的滚动定位**由组件自己负责（`CalendarView` 里 `scrollHost()` 向上找溢出容器再 `scrollTo`）。不放在 store 里：它是一次性 DOM 行为，没有跨视图状态。

**快捷键可能来自两处**：原生菜单的 accelerator 与 webview 的 `keydown`。两边都接到同一个 `act()`，按动作做 300ms 去重——这样无论系统先拦哪边都只跑一次。

## 7. 类型

- 字段名与 Rust 的 serde 输出一致（`snake_case`），不在前端做驼峰映射——多一层映射就多一处能写错的地方。
- 命令失败时抛的是 `{ kind, message, removed?, total? }`，用 `toAppError` 归一化后按 `kind` 分派，不要匹配 message 文本。
