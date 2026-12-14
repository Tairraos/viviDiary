# 前端约定

> 前端只做「显示与输入」。任何需要读写磁盘、压缩图片、算版本的事都在 Rust 侧。

## 1. 状态放在哪

| 状态 | 位置 | 理由 |
|---|---|---|
| 当前日记、标题正文、脏标记、保存时序 | `runtime/workspace.svelte.ts` | 只有一处能决定「何时写盘」，散开必然出现竞态 |
| 条目列表、冲突副本、跳过计数 | 同上 | 与保存同源 |
| 点中的空白日、新写/改日期 | 同上 + `runtime/entry-ops.ts` | 「没有 id 就不落盘」这条不变量必须和保存逻辑同源 |
| 设置、字体目录、字号、两个弹层开关（设置 / 空间管理） | `runtime/settings.svelte.ts` | 改动即生效，要能立刻写 CSS 变量；弹层开关要能被侧栏和快捷键同时拨 |
| 搜索词与命中 | `runtime/search.svelte.ts` | 输入防抖与结果生命周期独立于编辑 |
| 历史（本地快照 + 云端周版本）、面板开关 | `runtime/history.svelte.ts` | 两份来源不同的历史要一起展示；恢复动作只返回 `Entry`，落状态统一在 workspace |
| 未下载文件计数、启动弹窗、下载复查 | `runtime/pending.svelte.ts` | 下载是异步的，复查节奏集中在一处 |
| 窗口显示（首屏就绪后再 show） | `runtime/window.ts` | 与 Tauri 窗口打交道的唯一一处 |
| 启动锁（锁定、支持与否、忙碌、错误） | `runtime/lock.svelte.ts` | 锁着的时候界面只该有锁屏页，这个判断必须和「能不能读盘」同时成立；后端另有闸门兜底 |
| 提示条 | `runtime/toasts.svelte.ts` | 全局单例 |
| AI 起标题的请求与忙碌标记 | `runtime/title-ai.ts`（`aiBusy` 字段在 Workspace 上） | 它需要网络、会失败、有忙闲；Workspace 只想知道「标题该改成什么」 |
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
           *.ts（entry-ops / attachments / external-watch / dragdrop）  同一层里的协作模块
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
- 关掉 **`Toolbar`** 特性：Crepe 默认会在选中文字时弹一个气泡格式栏，和底部格式栏重复，而且会盖住正文。关掉之后选区变化只影响格式栏按钮的高亮（靠 `selectionchange` 重算），**格式只能从格式栏点**。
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
- **字号 A- / A+ 不走这张注册表**：它改的是「这屏内容多大」，属于全局设置而非文档格式，所以直接调 `settings.shrinkFont()/enlargeFont()`——换了编辑器、切了日记，字号都该保持不变。正文字体同理，但它只在设置面板里改，格式栏不再放下拉框。
- **字体作用域靠两个变量分开**：`--content-font` / `--content-code` 只被 `milkdown-theme.css` 映射到 `--crepe-font-*` 和源码模式的等宽字；`--font-body` / `--font-code` 留在 `app.css` 里固定为系统字体栈，界面一律不跟随用户选的字体。Crepe 把 `--crepe-font-*` 定义在 `.milkdown` 自身，所以映射必须带 `!important`。
- **字号只动一个变量**：级别换算成 px 写进 `--font-size-base`，Crepe 的标题/代码/引用都按基准算 em，一处改动全篇等比缩放；`FONT_SIZES` 与 `sizeOfLevel()` 在 `config/constants.ts`，越界由 `clampFontLevel()` 夹回。
- 字体清单来自后端 `list_fonts`（CoreText 枚举 + 字形探针），`settings.allFonts` 会把**当前正文字体**顶到第一位——用户换到没装这个字体的机器时，下拉框不能静默跳到别的选项。
- 列表的圆点与序号在 Crepe 里取 `--crepe-color-outline`（描边那档浅灰），所以要在 `milkdown-theme.css` 里显式改成 `--fg`，否则正文里像一排未激活的控件。列表项内部 `gap` 也从 Crepe 的 10px 压到 4px——圆点和文字之间空 10px 看着像两栏。
- **标题阶梯用 px 加法覆盖 Crepe 的 em 默认值**：`h5 = calc(var(--font-size-base) + 2px)`、h4 +4、h3 +6、h2 +8、h1 +10。Crepe 的 reset 给的是 `2.625em / 2.25em / 2em / 1.75em / 1.5em`，相邻差值是 0.375/0.25/0.25/0.25em，换算成 px 随字号浮动（16px 差 4–6px，20px 差 5–7.5px），用户要求「依次大 2px」就必须改成 px。
- **标题输入框固定 18px**（在 `Editor.svelte` 的 `.title`）：它等于第 3 级字号下的 H5，但它是**界面元素**，不是文档里的 H5，所以不跟 `--font-size-base` 走。
- **日期框在标题行右侧，历史按钮左边**（`ui/DateField.svelte`）：它是日记 id 的一部分，不是「这段文字的格式」，放格式栏里会让人以为在改格式。
- **魔术棒固定在格式栏最右**，不参与 `overflow-x` 滚动；`settings.llmReady`（三项都非空）为假时整个按钮不渲染。点了写 `workspace.title` + `markDirty()`，落盘仍走统一的自动保存。

## 5.1 Cmd+A 为什么要自己实现

原生菜单里的「全选」原本用的是预定义项（`PredefinedMenuItem::select_all`），它发的是 `selectAll:` 选择器，
**WKWebView 不实现它**。结果是：菜单快捷键先把 Cmd+A 从键盘夺走 → 选择器没人接 → 什么也不发生。

现在的做法：菜单项改成普通项（id = `select_all`），走 `vd:menu` 事件交给前端，按焦点分派：

| 焦点在 | 处理 |
|---|---|
| `input` / `textarea` | 原生 `select()` |
| 所见即所得编辑器 | `runtime/format.ts` 的 `selectAllContent()` → ProseMirror 的 `selectAll` 命令 |
| 其他地方 | `document.execCommand('selectAll')` 兜底 |

同时 `KEYMAP` 里也挂了 `a → select_all`：万一将来菜单项被去掉（或跑在没有原生菜单的环境），键盘路径仍然接得住。

## 5.2 日期是 id 的一部分，所以「改日期」不是改一个字段

id 形如 `2026-12-12-01`，文件在 `entries/<年>/<id>.md`，附件目录 `entries/<年>/<id>.assets`，
云端周历史 `_history/<年>/<id>/<周>.md`。**改日期 = 换 id**，这五处必须一起搬，漏一处就是
「日记还在，附件没了」。所以这件事只有一个入口：`entry-ops.setDate()` → `change_entry_date`。

**同一条事实顺手把「没打开日记就写盘」也挡掉了**：没有 id 就没有文件，所以 `flush` /
`snapshotNow` / `endSession` / `flushNow` 的第一句都是 `if (!this.activeId) return`；
`#touch()` 在没有 id 时只把 `dirty` 亮起来，不排任何定时器。

0.1.14 去掉了「日期未知的草稿」那一层：`draft` / `draftSeq` 全部删除，新写日记**永远是当天**。
少一个「没有 id 的临时态」，就不用再为它维护「不许保存」的一串特例，编辑器也不会因为
`activeId` 一直是 `null` 而需要换 key 重挂。

| 动作 | 走哪条路 |
|---|---|
| `新写日记` / `Cmd+N` | `entry-ops.newEntry` → `createOn(今天)`；今天已有日记就由后端顺延成 `-02` |
| 改已有日记的日期 | `flush()` → `changeDate(id, date)` → 换 id、`watchFrom(newId)`、重读历史 |
| 点没有日记的日历格子 | `entry-ops.showMissing`：只记下 `missingDate`，什么都不建 |

编辑器重建键是 `${activeId}:${mode}`：换日记、换模式整体重建，同一天的第二篇也自然换 key
（id 不同）。

## 5.3 日期选择器是自绘的，不用原生 input

原生 `input[type=date]` 的月份缩写、内边距、日历弹层由系统画，跟着系统语言走，没法跟侧栏
对齐。所以 `DateField` 只负责一个按钮（`2026年12月13日 周六`），点开的 `DatePicker` 用
`monthGrid()` 自己排七列，规矩和左侧日历一致：周一开头、有日记带点、今天描边。

- 弹层的年月游标只在**挂载时**取一次 `date || today`，且用 `untrack()` 读 prop——翻月是弹层
  内部状态，不该反过来改这篇日记的日期。
- 点外部收起（`window` 上挂 `mousedown`，`$effect` 负责解绑），`Esc` 收起并 `stopPropagation`，
  否则会连带关掉别的东西。
- 选中即 `workspace.setDate()`，然后立刻关闭；同一天点一下是空操作。

## 6. 时序规则

| 动作 | 时机 | 实现位置 |
|---|---|---|
| 落盘 | 脏了之后 **60 秒硬期限**（不从最后一次按键重新计时，连续打字也一定有落盘） | `workspace.#armAutosave` |
| 强制落盘 | 编辑区**失焦**（`Editor.svelte` 的 `onfocusout` → `flushNow`）/ 切日记 / `Cmd+S` / 关窗 | `workspace.flushNow` / `endSession` |
| 版本快照 | 编辑中**每小时**（`setInterval`，连续打字不漏；有更新才留，同一小时只留最新） | `workspace.#armSnapshot` |
| 版本快照 | 会话结束（空闲 5 分钟 / 切走 / 关窗） | `workspace.endSession` |
| 外部改动检查 | 每 25 秒查一次 mtime | `runtime/external-watch.ts`（自己落盘后要 `watchFrom` 挪基准点，否则下一次检查会把自己的写入当成外部改动） |
| 没打开日记（`activeId` 为空） | 不排任何定时器 | `workspace.#touch` 里 `if (!this.activeId) return` |
| 未下载复查 | 下载后每 4 秒扫一次，最多 20 轮 | `pending.#watchDownloads` |
| 搜索 | 输入防抖 180ms | `search.setQuery` |
| 菜单动作 | 原生菜单 → 事件 → `act()`，同动作 300ms 去重 | `runtime/menu.ts` / `App.svelte` |

**版本必须先落盘再拍快照**：快照读的是磁盘文件，脏着拍等于把旧内容存成版本。

**日历的滚动定位**由组件自己负责（`CalendarView` 里 `scrollHost()` 向上找溢出容器再 `scrollTo`）。不放在 store 里：它是一次性 DOM 行为，没有跨视图状态。

**快捷键可能来自两处**：原生菜单的 accelerator 与 webview 的 `keydown`。两边都接到同一个 `act()`，按动作做 300ms 去重——这样无论系统先拦哪边都只跑一次。

## 7. 类型

- 字段名与 Rust 的 serde 输出一致（`snake_case`），不在前端做驼峰映射——多一层映射就多一处能写错的地方。
- 命令失败时抛的是 `{ kind, message, removed?, total? }`，用 `toAppError` 归一化后按 `kind` 分派，不要匹配 message 文本。
