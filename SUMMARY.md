# Table of contents

* [DragonFlyBSD 中文文档](README.md)
* [编辑日志](CHANGELOG.md)
* [译者说明](yi-zhe-shuo-ming.md)

## 常见问题（FAQ）

* [常见问题（FAQ）](faq/FAQ-English.md)

## 通用文档

* [通用文档](documentation/index.md)

### 用户信息

* [支持的硬件](supportedhardware.md)
* [笔记本电脑上的 DragonFly](user/DragonFlyOnLaptops.md)
* [DragonFly 笔记本节能](user/Powersave.md)
* [作为 KVM 客户机的 DragonFly](howtos/kvmguest.md)
* [虚拟化：NVMM 虚拟机监控器](howtos/nvmm.md)
* [Web 浏览器](howtos/WebBrowsers.md)
* [swapcache](howtos/swapcache.md)
* [与 Linux 的比较](user/Comparison_with_Linux.md)
* [贡献的软件](user/ContribSoftware.md)
* [术语表](user/GlossaryOfTerms.md)

### 开发者信息

#### 编程

* [DragonFly 开发者信息](developer/Development.md)
* [devfs](developer/devfs.md)
* [DragonFly BSD 许可证](developer/DragonFly_BSD_License.md)
* [DragonFly 技术](developer/DragonFly_Technologies.md)
* [内核模块调试](developer/KmodDebugging.md)
* [锁定与同步](developer/Locking_and_Synchronization.md)
* [掌握 DragonFly git 存储库](developer/TypicalGitUsage.md)
* [DragonFly BSD 源代码完整历史](developer/dfly_source_full_history.md)
* [调试 DragonFly 内核](user/DebugKernelCrashDumps.md)
* [在 DragonFly BSD 下进行 C 开发](developer/c_development_under_dragonfly_bsd.md)
* [DragonFly 虚拟内核一瞥](developer/VirtualKernelPeek.md)

#### 项目

* [检查点特性](developer/CheckpointFeatures.md)
* [NetMP](developer/NetMP.md)
* [使用新内核启动](developer/NewkernelBoot.md)
* [回归测试](developer/RegressionTest.md)
* [标准符合性项目](developer/StandardsConformanceProject.md)
* [网络栈（状态）](developer/Status-NetworkStack.md)
* [KTR 及相关工具的计划增强详情](developer/ktrenhancements.md)
* [HAMMER 愿望清单](developer/hammerwishlist.md)
* [GEM 与 KMS 的移植](developer/GEMdrmKMS.md)
* [手动构建 X 及更多组件](developer/manually_build_x_and_beyond.md)

#### GSoC 笔记与页面

* [Google Summer of Code 2008](developer/GoogleSoC2008.md)
* [将 DragonFly 移植到 AMD64 架构](developer/AMD64GSoC.md)
* [在 2008 年 SoC 期间增强 dma(8)](developer/EnhanceDmaGSoC.md)
* [Device Mapper 镜像目标](developer/dmmirror.md)
* [GSoC 学生](developer/GoogleSoCStudent.md)
* [Google Summer of Code 2009](developer/gsoc2009.md)
* [Google Summer of Code 2009 学生指南](developer/gsoc2009student.md)
* [Google Summer of Code 2010](developer/gsoc2010.md)
* [Google Summer of Code 2010 学生指南](developer/gsoc2010student.md)
* [Google Summer of Code 2011](developer/gsoc2011.md)
* [Google Summer of Code 2011 学生指南](developer/gsoc2011student.md)
* [Google Summer of Code 2012](developer/gsoc2012.md)
* [Google Summer of Code 2012 学生指南](developer/gsoc2012student.md)
* [Google Summer of Code 2014 创意](developer/gsoc2014ideas.md)

#### 开发者笔记

* [Alex Hornung 待办](developer/alexh_todo.md)
* [Antonio Huete 待办](developer/tuxillo_TODO.md)
* [lentferj](developer/lentferj.md)
* [josepht](developer/josepht.md)
* [luxh](developer/luxh.md)
* [Simon Schubert 待办](developer/SimonsTODOs.md)
* [DPorts 待办列表](dports/TODO.md)

### 面向所有人的 How-To

#### 系统相关

* [DragonFly BSD 的设备特定信息](howtos/HowToDevice.md)
* [如何使用 LiveCD 构建内核](howtos/HowToBuildKernelFromLiveCD.md)
* [如何获取核心转储](howtos/HowToCreateACoreDump.md)
* [如何调试 vkernel](howtos/HowToDebugVKernels.md)
* [如何安装 KVM 客户机](howtos/HowToKvmGuest.md)
* [如何使用 UHIDD](howtos/HowToUseUHIDD.md)
* [如何进行压力测试](howtos/HowToStressTest.md)
* [如何开发内核模块](howtos/HowTo_Develop_Kernel_Modules.md)
* [DragonFly BSD 新内核开发者指南](howtos/howtonewkerneldeveloper.md)
* [如何重装 HAMMER](howtos/howto_reinstall_hammer.md)
* [HAMMER PFS 从属镜像](howtos/hammer-pfs-slave-mirroring.md)
* [如何恢复 HAMMER 文件系统上的数据](howtos/howtorecoverdataonhammerfs.md)
* [HAMMER 文件系统时间滑块工具](howtos/howtoslide.md)
* [如何将 VMware 磁盘迁移到 VirtualBox](howtos/howtomovevmwaredisk.md)
* [如何移植到 DragonFly](howtos/howtoporttodragonfly.md)
* [如何使用 DragonFlyBSD 与 natacontrol 设置简易软件 RAID](howtos/howtosoftwareraid.md)

#### 应用相关

* [使用 DragonFlyBSD 构建过滤网桥](howtos/HowToFilteringBridge.md)
* [如何同时使用 pf 处理 IPv6 与 IPv4](howtos/HowToPF6and4.md)
* [DragonFlyBSD 上的 Firefox 与 Flashplayer](howtos/HowToFirefoxandFlashplayer.md)
* [如何使用 fromcvs](howtos/HowToFromcvs.md)
* [如何安装 MPD](howtos/HowToInstallingMPD.md)
* [DragonFlyBSD 上的 KDE](howtos/HowToKde.md)
* [如何挂载 Windows 共享](howtos/HowToMountWindowsShares.md)
* [设置 TFTP 服务器](howtos/HowToSetupATFTPServer.md)
* [如何使用 VMware Player](howtos/HowToVMwarePlayer.md)
* [使用 dma 通过 Gmail 发送邮件](howtos/HowTo_dma_gmail.md)
* [如何设置 ipw2200](howtos/HowToSetUpIpw2200.md)
* [如何在 DragonFly 上搭建桌面](how_to_get_to_the_desktop.md)

#### 镜像

* [如何使用 Git 镜像 DragonFly](howtos/How_to_mirror_DragonFly_with_Git.md)

### 实际部署

* [面向 Microsoft Windows、Linux、BSD 与 Mac OS X 客户端的实时备份服务器](real_time_backup_server_for_microsoft_windows__44___linux__44___bsd_and_mac_os_x_clients.md)

## 手册

* [DragonFly BSD 手册](handbook/index.md)
* [简介](handbook/introduction.md)
* [安装 DragonFly BSD](handbook/Installation.md)
* [UNIX 基础](handbook/UnixBasics.md)
* [用户与基本账户管理](handbook/Users.md)
* [DragonFly BSD 快速入门](handbook/environmentquickstart.md)
* [升级](handbook/Upgrading.md)
* [配置 DragonFly 内核](handbook/ConfigureKernel.md)
* [配置与调优](handbook/Configuration.md)
* [机器设置示例](handbook/SpecificMachineConfig.md)
* [X Window 系统](handbook/X.md)
* [DragonFly 虚拟内核](handbook/vkernel.md)
* [DragonFly 启动过程](handbook/Booting.md)
* [安全](handbook/Security.md)
* [Jails](handbook/Jails.md)
* [如何运行更安全的浏览器](handbook/RunSecureBrowser.md)
* [无线网络快速入门](newhandbook/WirelessNetwork.md)
* [串行通信](newhandbook/serial_communications.md)

## DPorts 使用

* [DPorts 与 pkg(8)](howtos/DPortsUsage.md)

## DPorts 贡献

* [DPorts 贡献指南](howtos/DPortsContributions.md)

## 代码赏金

* [代码赏金](developer/Code_Bounties.md)

## 编程项目

* [DragonFly 项目](developer/ProjectsPage.md)

## 研究项目

* [DragonFly 研究项目](developer/researchprojectspage.md)
