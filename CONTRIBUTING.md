# 贡献指南

欢迎参与 DragonFlyBSD 社区维基中文翻译。提交前请阅读 [AGENTS.md](AGENTS.md) 与 [yi-zhe-shuo-ming.md](yi-zhe-shuo-ming.md)。

## 基本要求

- 以 `.work/baseline/` 中的英文基线为唯一依据（必要时按版本钉回取上游），不复制旧中文译文或机器译文。
- 术语一致：`Port` 保持首字母大写，集合/复数写作 `Ports`；`jail`、`vkernel`、`HAMMER` 等保持英文。
- 第二人称用“你”；引号用“”，不用「」；中英文之间加半角空格。
- 命令、配置、版本号、用户名、URL、IP 不改动；代码块只翻译注释。
- 禁止 HTML；表格使用 Markdown；中文页不得引用远程图片。
- 修改逐个手动完成，禁止批量替换正文。

## 提交步骤

1. 读取对应 `.work/baseline/` 英文基线，必要时按版本钉回取上游原文件。
2. 逐句翻译并自校；链接使用相对路径，图片指向 `assets/`。
3. 更新 `CHANGELOG.md`。
4. 运行检查：

   ```sh
   # 在仓库根目录
   tools/sync-dfly-docs/target/release/sync-dfly-docs.exe check --root .
   ```

5. 提交 PR，说明修改页面与原因。

## 报告问题

- 原文错误、死链、图片缺失：附上上游 URL 与截图，添加译者注而非静默改写。
- 术语争议：先在 issue 中讨论，达成一致后更新 `yi-zhe-shuo-ming.md`。
