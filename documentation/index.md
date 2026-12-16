# 通用文档

## 用户信息

- [手册](../handbook/index.md)
- [如何使用 DPorts](../howtos/DPortsUsage.md)

### 硬件

- [支持的硬件](../supportedhardware.md)
- [笔记本电脑上的 DragonFly](../user/DragonFlyOnLaptops.md)
- [节能](../user/Powersave.md)
- [作为 KVM 客户机的 DragonFly](../howtos/kvmguest.md)

### 其他

- [虚拟化：NVMM 虚拟机监控器](../howtos/nvmm.md)
- [Web 浏览器](../howtos/WebBrowsers.md)
- [设置 swapcache](../howtos/swapcache.md)
- [与 Linux 的比较](../user/Comparison_with_Linux.md)
- [贡献的软件](../user/ContribSoftware.md)
- [术语表](../user/GlossaryOfTerms.md)

## 开发者信息

### 编程

- [开发](../developer/Development.md)
- [DevFS](../developer/devfs.md)
- [DragonFly BSD 许可证](../developer/DragonFly_BSD_License.md)
- [DragonFly 技术](../developer/DragonFly_Technologies.md)
- [内核模块调试](../developer/KmodDebugging.md)
- [锁定与同步](../developer/Locking_and_Synchronization.md)
- [Git 的典型用法](../developer/TypicalGitUsage.md)
- [如何使用 git 提交补丁](../developer/TypicalGitUsage.md)
- [DragonFly BSD 源代码完整历史](../developer/dfly_source_full_history.md)
- [如何创建用于调试的崩溃转储](../user/DebugKernelCrashDumps.md)
- [在 DragonFly BSD 下进行 C 开发](../developer/c_development_under_dragonfly_bsd.md)
- [虚拟内核窥探](../developer/VirtualKernelPeek.md)
- [代码赏金](../developer/Code_Bounties.md)

### 项目

- [项目页面](../developer/ProjectsPage.md)
- [研究项目页面](../developer/researchprojectspage.md)
- [检查点特性](../developer/CheckpointFeatures.md)
- [NetMP](../developer/NetMP.md)
- [新内核启动](../developer/NewkernelBoot.md)
- [回归测试](../developer/RegressionTest.md)
- [标准符合性项目](../developer/StandardsConformanceProject.md)
- [网络栈（状态）](../developer/Status-NetworkStack.md)
- [KTR 增强](../developer/ktrenhancements.md)
- [HAMMER 愿望清单](../developer/hammerwishlist.md)
- [GEM DRM KMS](../developer/GEMdrmKMS.md)
- [手动构建 X 及更多组件](../developer/manually_build_x_and_beyond.md)

## Google Summer of Code 笔记与页面

- [AMD64 GSoC](../developer/AMD64GSoC.md)
- [Enhance DMA GSoC](../developer/EnhanceDmaGSoC.md)
- [DM Mirror GSoC](../developer/dmmirror.md)
- [GSoC 学生](../developer/GoogleSoCStudent.md)
- [2008 年 Summer of Code 项目](../developer/GoogleSoC2008.md)
- [2009 年 Summer of Code 项目](../developer/gsoc2009.md)
- [2009 年 Summer of Code 学生指南](../developer/gsoc2009student.md)
- [2010 年 Summer of Code 项目](../developer/gsoc2010.md)
- [2010 年 Summer of Code 学生指南](../developer/gsoc2010student.md)
- [2011 年 Summer of Code 项目](../developer/gsoc2011.md)
- [2011 年 Summer of Code 学生指南](../developer/gsoc2011student.md)
- [2012 年 Summer of Code 项目](../developer/gsoc2012.md)
- [2012 年 Summer of Code 学生指南](../developer/gsoc2012student.md)
- [2014 年 Summer of Code 创意页面](../developer/gsoc2014ideas.md)

### 开发者笔记

- [Alex Hornung 待办](../developer/alexh_todo.md)
- [Antonio Huete 待办](../developer/tuxillo_TODO.md)
- [Jan Lentfer（lentferj@）](../developer/lentferj.md)
- [Joe Talbott（josepht@）](../developer/josepht.md)
- [Max Herrgard（luxh）](../developer/luxh.md)
- [Simon Schubert 待办](../developer/SimonsTODOs.md)
- [DPorts 待办](../dports/TODO.md)

## 面向所有人的 How-To

### 系统相关

- [通用设备 How-To](../howtos/HowToDevice.md)
- [如何使用 LiveCD 构建内核](../howtos/HowToBuildKernelFromLiveCD.md)
- [如何创建核心转储](../howtos/HowToCreateACoreDump.md)
- [如何调试 vkernel](../howtos/HowToDebugVKernels.md)
- [如何将 DragonFly 安装为 KVM 客户机](../howtos/HowToKvmGuest.md)
- [如何使用 UHIDD](../howtos/HowToUseUHIDD.md)
- [如何设置压力测试](../howtos/HowToStressTest.md)
- [如何开发内核模块](../howtos/HowTo_Develop_Kernel_Modules.md)
- [如何进行内核开发](../howtos/howtonewkerneldeveloper.md)
- [如何重装 HAMMER](../howtos/howto_reinstall_hammer.md)
- [如何实现 HAMMER PFS 从属镜像](../howtos/hammer-pfs-slave-mirroring.md)
- [如何恢复 HAMMER 文件系统上的数据](../howtos/howtorecoverdataonhammerfs.md)
- [如何使用 HAMMER 文件系统时间滑块工具（Slider）](../howtos/howtoslide.md)
- [如何将 VMware 磁盘迁移到 VirtualBox](../howtos/howtomovevmwaredisk.md)
- [如何移植到 DragonFly](../howtos/howtoporttodragonfly.md)
- [如何使用 DragonFlyBSD 与 natacontrol 设置简易软件 RAID](../howtos/howtosoftwareraid.md)

### 应用相关

- [如何创建过滤网桥](../howtos/HowToFilteringBridge.md)
- [如何在同一套隧道中同时使用 pf 处理 IPv6 与 IPv4](../howtos/HowToPF6and4.md)
- [如何在 Firefox 上安装 Flash](../howtos/HowToFirefoxandFlashplayer.md)
- [如何使用 fromcvs](../howtos/HowToFromcvs.md)
- [如何安装 MPD](../howtos/HowToInstallingMPD.md)
- [如何设置 KDE](../howtos/HowToKde.md)
- [如何挂载 Windows 共享](../howtos/HowToMountWindowsShares.md)
- [如何设置 TFTP](../howtos/HowToSetupATFTPServer.md)
- [如何设置 VMware Player](../howtos/HowToVMwarePlayer.md)
- [如何配合 GMail 使用 DMA](../howtos/HowTo_dma_gmail.md)
- [如何设置 ipw2000 驱动程序](../howtos/HowToSetUpIpw2200.md)
- [如何进入桌面](../how_to_get_to_the_desktop.md)

### 镜像

- [如何使用 Git 镜像 DragonFly](../howtos/How_to_mirror_DragonFly_with_Git.md)

## DragonFly 与 HAMMER 的实际部署

- [面向 Microsoft Windows、Linux、BSD 与 Mac OS X 客户端的实时备份服务器](../real_time_backup_server_for_microsoft_windows__44___linux__44___bsd_and_mac_os_x_clients.md)
