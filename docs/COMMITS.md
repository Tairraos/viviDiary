# 提交规范

采用 Conventional Commits。机器可解析，人能读，后续可直接据此生成变更日志。

## 格式

```
<type>(<scope>): <subject>

<body 可选，说明"为什么"而不是"做了什么">

<footer 可选：BREAKING CHANGE / Closes #12>
```

- `subject` 用中文，祈使句，不超过 50 字，句末不加句号。
- 一次提交只做一件事。跨层重构与功能改动必须分开，方便单独回滚。
- 禁止把 `WIP`、`tmp`、`fix typo` 反复堆进 main；未完成的改动留在分支。

## type

| type | 用途 |
|---|---|
| `feat` | 新功能（用户可感知） |
| `fix` | 修缺陷 |
| `refactor` | 不改变行为的结构改动 |
| `docs` | 只改文档 |
| `test` | 只改测试或门禁 |
| `build` | 依赖、构建脚本、打包配置 |
| `ci` | workflow 与 CI 配置 |
| `chore` | 杂项（版本号、格式化、清理） |
| `perf` | 性能优化 |

## scope

取层名或模块名，尽量短：`ui`、`runtime`、`service`、`repo`、`config`、`image`、`index`、`version`、`release`、`docs`。

## 示例

```
feat(repo): 日记写入改为临时文件 + rename 的原子写
fix(image): 修正 EXIF 方向导致压缩后图片倒置
build(release): 本地发布脚本跳过 codesign 失败而非中断
docs(ci): 落盘 CI 三问结果与 workflow 对应关系
chore: 版本号升至 0.1.4
```

## 提交前检查（本地钩子与其一致）

```bash
pnpm guard:version && pnpm arch && pnpm test
```
