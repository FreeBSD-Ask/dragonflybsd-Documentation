# Google Summer of Code 2014 创意

## 内核项目

- 支持超过 64 个 CPU。更多信息见[这里](http://lists.dragonflybsd.org/pipermail/kernel/2014-February/063062.html)。

- 把 BSD 虚拟机监控器 [bhyve](http://bhyve.org/) 移植到 DragonFly。

- 改进 HAMMER2 文件系统。

- 添加 Linux 64 位兼容性（在我看来，更好的时间利用方式是为 DragonFly 提供 bhyve 或 VirtualBox 这类快速虚拟机）。

## 用户态项目

- 切换到 `llvm/clang`。更多信息见[这里](http://www.dragonflybsd.org/docs/developer/clang/)。

- 用 [Unbound](http://unbound.net/) 替换 `bind`。

- 用 [OpenSMTPd](http://www.opensmtpd.org) 替换 `sendmail`。

- 移植 VirtualBox。

- 移植 Video4Linux，从而在 DragonFly 中获得网络摄像头支持。

- 交叉编译 [Rust](http://www.rust-lang.org) 语言编译器。

## 实验

- 在内核模块中试验 [Rust](http://www.rust-lang.org)。

## 文档

- 清理 Wiki。

- 重新设计网站，使用 bootstrap 之类使其看起来更现代。
