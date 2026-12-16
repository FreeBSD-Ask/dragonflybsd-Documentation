# Antonio Huete 待办

这是我的个人待办，我会尽量保持更新。格式为简短描述、附加的一些注释以及状态。如果需要更长的分析或解释，会创建单独页面并从此处链接过去。

## OpenGrok

| 描述 | 注释 | 状态 |
| --- | --- | --- |
| 在 FreeBSD Ports 中创建 opengrok-tools | OpenGrok 脚本已用 Python 重写，因此我以类似 Port 的方式创建了 devel/py-opengrok-tools，其依赖会在 Ports 内解析。链接：[Rev 491363](https://svnweb.freebsd.org/ports?view=revision&revision=491363) | 已完成 |
| 把 FreeBSD Ports 中的 devel/opengrok 更新到最新 | 该 Port 应同时适用于 DragonFly BSD 与 FreeBSD | 进行中 |
| 重写 Port 提取脚本 | 最初想法是编写一个多进程 Python 脚本，以更干净的方式并行提取多个 Port。当前的提取脚本太混乱。 | 待处理 |
