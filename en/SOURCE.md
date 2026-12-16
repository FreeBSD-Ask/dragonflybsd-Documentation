# 英文源同步记录

- 上游仓库：<https://gitweb.dragonflybsd.org/?p=ikiwiki.git>
- 上游页面：<https://www.dragonflybsd.org/docs/>
- 版本钉：`d0b0e77dc8eb05208fb1f3149c065cd79ee860c9`
- 抓取日期：2026-12-16
- 复核日期：2026-12-16；`748c2b8..d0b0e77` 仅涉及 `HowToManageThisSite`、`sandbox`、`local.css`、`favicon.ico` 与 `robots.txt`，均不在 107 页翻译范围，页面正文无变化，沿用既有抓取。
- 页面数：107
- 嵌套路径归并：13 页（上游 `docs/docs/...` 缺陷，中文路径归并到逻辑路径）
- 死链：见下表
- 本目录中的 `.mdwn` 为上游原文，保持原样，不得编辑。

## 死链（抓取时返回非 200）

| 页面 | URL | 状态 |
| --- | --- | --- |
| Switch Mail Transfer Agent | https://www.dragonflybsd.org/docs/handbook/mta/ | HTTP 404 |


## 缺失图片（上游 404，中文页以占位说明处理）

| 页面 | 图片 | 处理 |
| --- | --- | --- |
| `developer/VirtualKernelPeek.md` | `dbsd-vm.png` | 上游 404，渲染为“原图缺失”占位 |
| `developer/VirtualKernelPeek.md` | `vaddr.png` | 上游 404，渲染为“原图缺失”占位 |
| `developer/VirtualKernelPeek.md` | `vpte.png` | 上游 404，渲染为“原图缺失”占位 |


## 路径偏离

上游的 General documentation 索引把部分链接写成 `docs/...` 相对路径，实际页面位于 `docs/docs/...`；另有 Handbook 的两个补充页（WirelessNetwork、serial communications）位于同一嵌套层级。中文输出把 `docs/docs/...` 归并为 `docs/...` 的逻辑路径，并在链接中同步改写。`en/` 保留上游原路径，因此这 13 页的中英路径不是逐字符相同，其余页面严格一一对应。

## 标题规范化

上游 Wiki 页面常把每一节直接写成一级标题，没有单独的页标题 H1。中文页按 GitBook 规范为每页设置唯一的页标题 H1，并把第二个及后续 H1 子树整体降一级（其下级标题同步降级），保持相对层级与标题文本不变。共调整 23 页、255 个标题；不拆页，页面 slug 与上游页面仍一一对应。

## 页面清单

| 英文源 | 上游路径 | 中文路径 | SHA-256 | 最后编辑 |
| --- | --- | --- | --- | --- |
| `developer/alexh_todo/index.mdwn` | `docs/developer/alexh_todo/index.mdwn` | `developer/alexh_todo.md` | `20b19c22c601776d097c123706024b2551176efb31956a37a05369204a008474` | Tue Jul 24 12:48:44 2018 |
| `developer/AMD64GSoC.mdwn` | `docs/developer/AMD64GSoC.mdwn` | `developer/AMD64GSoC.md` | `d479c1e6e9b59c6048326f88117411fee2c584c064df181742292a69a8a7d09c` | Sun May 23 06:22:46 2010 |
| `developer/c_development_under_dragonfly_bsd/index.mdwn` | `docs/developer/c_development_under_dragonfly_bsd/index.mdwn` | `developer/c_development_under_dragonfly_bsd.md` | `a17fc0f634dfa007c6ed7be5d314ad8bbf2ec85d56f865e795067c0a95004ec1` | Sun May 23 06:22:46 2010 |
| `developer/CheckpointFeatures.mdwn` | `docs/developer/CheckpointFeatures.mdwn` | `developer/CheckpointFeatures.md` | `e88f0b0801c1d2b888384e51da67f2bce67441252b4c65a63f3f7f3bd673815c` | Wed Mar 10 16:52:12 2010 |
| `developer/Code_Bounties.mdwn` | `docs/developer/Code_Bounties.mdwn` | `developer/Code_Bounties.md` | `443c7b1bd266431395b15c50882f14cd233e8ac4d91fcae737679546db14565c` | Mon Nov  2 14:16:14 2026 |
| `developer/Development.mdwn` | `docs/developer/Development.mdwn` | `developer/Development.md` | `982aef1d0598f6aad6e135416909dfcb21c0e89b7acc2e62aca762ec896a7046` | Fri Jul 23 00:41:47 2021 |
| `developer/devfs/index.mdwn` | `docs/developer/devfs/index.mdwn` | `developer/devfs.md` | `b50090b15e2afe9a5fd1ad7086de1e298ef7213f4fbfe5c8609d8ff3ff7c4367` | Sun May 23 06:22:46 2010 |
| `developer/dfly_source_full_history/index.mdwn` | `docs/developer/dfly_source_full_history/index.mdwn` | `developer/dfly_source_full_history.md` | `52f532b37f1512b1f7c4e0e59f1b6a8390c37ce29c5b9304a5aebb5bbfff1b91` | Fri Jul 23 00:41:47 2021 |
| `developer/dmmirror/index.mdwn` | `docs/developer/dmmirror/index.mdwn` | `developer/dmmirror.md` | `68b4c18d826595d6932d33d4e1ac09af3dc1955e8b703d1c91fc3b2667eb3ca0` | Tue Jul 24 12:48:44 2018 |
| `developer/DragonFly_BSD_License.mdwn` | `docs/developer/DragonFly_BSD_License.mdwn` | `developer/DragonFly_BSD_License.md` | `7bad7929970aefd1ed397cdfc9a7f74fd8d7fdbdc08f729c5ce164171b499124` | Sun May 23 06:22:46 2010 |
| `developer/DragonFly_Technologies.mdwn` | `docs/developer/DragonFly_Technologies.mdwn` | `developer/DragonFly_Technologies.md` | `239337f45dd43ca3b175bc84e264019cd2074344114729b4400687d720803065` | Sun May 23 06:22:46 2010 |
| `developer/EnhanceDmaGSoC.mdwn` | `docs/developer/EnhanceDmaGSoC.mdwn` | `developer/EnhanceDmaGSoC.md` | `5b0320d00d772efa68b3f201eb00b2101c846ddf7ed83545b3aa69693300f4e7` | Sun May 23 06:22:46 2010 |
| `developer/GEMdrmKMS/index.mdwn` | `docs/developer/GEMdrmKMS/index.mdwn` | `developer/GEMdrmKMS.md` | `926378429569d329675a046c4a827474f530773cb50587d09d2f9025abec625a` | Tue Dec 14 06:08:20 2010 |
| `developer/GoogleSoC2008.mdwn` | `docs/developer/GoogleSoC2008.mdwn` | `developer/GoogleSoC2008.md` | `50c1bb92ae818dbfa349bca4386f4db748bd07ad3702fcd8d1ca627bb5f67553` | Wed Mar 10 16:52:12 2010 |
| `developer/GoogleSoCStudent/index.mdwn` | `docs/developer/GoogleSoCStudent/index.mdwn` | `developer/GoogleSoCStudent.md` | `41c2f0485b743728e4b2c7d580a3a6e4da2efadf4454d6d3830d1cf6ffea9143` | Tue Jul 24 12:48:44 2018 |
| `developer/gsoc2009/index.mdwn` | `docs/developer/gsoc2009/index.mdwn` | `developer/gsoc2009.md` | `b769d3a42293061d2965896b0800e93489f59eeacd3246655299611f8f25d7bc` | Sun May 23 06:22:46 2010 |
| `developer/gsoc2009student/index.mdwn` | `docs/developer/gsoc2009student/index.mdwn` | `developer/gsoc2009student.md` | `1a7058e03071f1dee689a53d3f3a968dffdefb7063c0c9d12dbe26395f4dc5e7` | Sun May 23 06:22:46 2010 |
| `developer/gsoc2010/index.mdwn` | `docs/developer/gsoc2010/index.mdwn` | `developer/gsoc2010.md` | `5ea4bf5464518e9e65e9ba3ef8c158c4be756294a7d23184db51fffeed045af8` | Tue Dec 14 06:08:20 2010 |
| `developer/gsoc2010student/index.mdwn` | `docs/developer/gsoc2010student/index.mdwn` | `developer/gsoc2010student.md` | `60d4f95fea9967c8c1023af86e00bbe501892c1dd9d1e5847b30eaed1a66f196` | Sun May 23 06:22:46 2010 |
| `developer/gsoc2011/index.mdwn` | `docs/developer/gsoc2011/index.mdwn` | `developer/gsoc2011.md` | `f3b5e3d1561ceac5ba3ca7b66f7f574320540237eb3f308dfc5ee3c7a0a65ae4` | Tue Jul 24 12:48:44 2018 |
| `developer/gsoc2011student/index.mdwn` | `docs/developer/gsoc2011student/index.mdwn` | `developer/gsoc2011student.md` | `f23bcb37375f32a986c336c1bdabcb078f03fe409946b719fd2124d59fa388b4` | Tue Jul 24 12:48:44 2018 |
| `developer/gsoc2012/index.mdwn` | `docs/developer/gsoc2012/index.mdwn` | `developer/gsoc2012.md` | `c60f5c954bf51489966c82b55168feaacf5e81e2332a98b4e693dcc89213e3a0` | Tue Jul 24 12:48:44 2018 |
| `developer/gsoc2012student/index.mdwn` | `docs/developer/gsoc2012student/index.mdwn` | `developer/gsoc2012student.md` | `31dc6eb764c75286617e809d1937f124b0733503412c2d1f114f8be59e9d1461` | Tue Jul 24 12:48:44 2018 |
| `developer/gsoc2014ideas/index.mdwn` | `docs/developer/gsoc2014ideas/index.mdwn` | `developer/gsoc2014ideas.md` | `7b7f0d779d735452ab92fc18654bca158587d852305ecbc425874cb64f892cb8` | Tue Jul 24 12:48:44 2018 |
| `developer/hammerwishlist/index.mdwn` | `docs/developer/hammerwishlist/index.mdwn` | `developer/hammerwishlist.md` | `de5ba2e52588573e77850f5302d66147fd3fbe4ed3713b9b5d8768b3f7fcf7e1` | Tue Jul 24 12:48:44 2018 |
| `docs/developer/josepht/index.mdwn` | `docs/docs/developer/josepht/index.mdwn` | `developer/josepht.md` | `804487128bfae61d08b5524bb590b653880026d3bb473ba54ca6be5f9e2c70c3` | Tue Jul 24 12:48:44 2018 |
| `developer/KmodDebugging.mdwn` | `docs/developer/KmodDebugging.mdwn` | `developer/KmodDebugging.md` | `f40c4939c5544fd0cfd9b12dcfec70d8ec6190c33d5f3aa18162c396e7ddddeb` | Tue Dec 14 06:08:20 2010 |
| `developer/ktrenhancements/index.mdwn` | `docs/developer/ktrenhancements/index.mdwn` | `developer/ktrenhancements.md` | `e2c0fdc8f341e4c7982fa9c4f28ba653de0deae8c06c3a841acad7b97dbf9983` | Sun May 23 06:22:46 2010 |
| `docs/developer/lentferj/index.mdwn` | `docs/docs/developer/lentferj/index.mdwn` | `developer/lentferj.md` | `943306417f4bd9361f5be0baacbde1aa845033d4016fffcb1ef2e62874b8915c` | Tue Jul 24 12:48:44 2018 |
| `developer/Locking_and_Synchronization/index.mdwn` | `docs/developer/Locking_and_Synchronization/index.mdwn` | `developer/Locking_and_Synchronization.md` | `e8d0c27e04f83d98c8a2b0ae1b376b155de331082a38b1e3466b1ffeabf2a6ef` | Tue Jul 24 12:48:44 2018 |
| `developer/luxh/index.mdwn` | `docs/developer/luxh/index.mdwn` | `developer/luxh.md` | `e59b396bd7b195bfdd1b6c9bd1f21eb2feb0bd3f61d8014f6ab3e4d7a945908a` | Tue Jul 24 12:48:44 2018 |
| `developer/manually_build_x_and_beyond/index.mdwn` | `docs/developer/manually_build_x_and_beyond/index.mdwn` | `developer/manually_build_x_and_beyond.md` | `227223ca2414f92064000b7a09749c0e72954874c9834e4a9c4106b27c74d6df` | Tue Dec 14 06:08:20 2010 |
| `developer/NetMP.mdwn` | `docs/developer/NetMP.mdwn` | `developer/NetMP.md` | `4bc25661d0006d690a793f3f2d46bff067a98a53e7e5d97dc8b3b5b5eec51e4f` | Wed Mar 10 16:52:12 2010 |
| `developer/NewkernelBoot.mdwn` | `docs/developer/NewkernelBoot.mdwn` | `developer/NewkernelBoot.md` | `7e8b2f87ca58204ceded4d234da848b0723659b4aa840351832b58938a03baf8` | Tue Jul 24 12:48:44 2018 |
| `developer/ProjectsPage.mdwn` | `docs/developer/ProjectsPage.mdwn` | `developer/ProjectsPage.md` | `423aeed3d7570a87e8eb26a51711b73aec97b380a874f9b1824710577d69d6cf` | Sat Aug 16 23:59:45 2025 |
| `developer/RegressionTest.mdwn` | `docs/developer/RegressionTest.mdwn` | `developer/RegressionTest.md` | `76db3dfbc131db27c8f6f7bfe5f2f0d6d73aee04681851d29bb0a050021ea7dc` | Sun May 23 06:22:46 2010 |
| `developer/researchprojectspage/index.mdwn` | `docs/developer/researchprojectspage/index.mdwn` | `developer/researchprojectspage.md` | `4e2d74794421dde1b99be028fa961a6d409b5edbf133d47af09d02b8a72d9793` | Tue Jul 24 12:48:44 2018 |
| `developer/SimonsTODOs.mdwn` | `docs/developer/SimonsTODOs.mdwn` | `developer/SimonsTODOs.md` | `8bb978a5a1c4c36ab2f2326f3685fccc9db771223a57b97c57828f096c394d4f` | Sun May 23 06:22:46 2010 |
| `developer/StandardsConformanceProject.mdwn` | `docs/developer/StandardsConformanceProject.mdwn` | `developer/StandardsConformanceProject.md` | `0c2b75fb207dc568bf30d5ac6b3e5b8ef4422498a9d5670da65fcb8359506376` | Sun May 23 06:22:46 2010 |
| `developer/Status-NetworkStack.mdwn` | `docs/developer/Status-NetworkStack.mdwn` | `developer/Status-NetworkStack.md` | `a17caea766514633f68f95c0f64d8bc28833544247ce19c46a6932cd6cf9e7eb` | Wed Mar 10 16:52:12 2010 |
| `developer/tuxillo_TODO/index.mdwn` | `docs/developer/tuxillo_TODO/index.mdwn` | `developer/tuxillo_TODO.md` | `673c08274cd521ddd9c50b671407878e71de3955ffea77b3932fb8569e3e5074` | Mon Mar  4 07:14:40 2019 |
| `developer/TypicalGitUsage.mdwn` | `docs/developer/TypicalGitUsage.mdwn` | `developer/TypicalGitUsage.md` | `3b0458e3582c59ab164b6df1b9fc8f1e31798ba7b8a76c3ed78bd443c14fe4a0` | Tue Jul 24 12:48:44 2018 |
| `developer/VirtualKernelPeek/index.mdwn` | `docs/developer/VirtualKernelPeek/index.mdwn` | `developer/VirtualKernelPeek.md` | `88a00bc99526ac655721e31234a33f957e328d22a747cd06469ea46fa4b3c82c` | Sun May 23 06:22:46 2010 |
| `documentation/index.mdwn` | `docs/documentation/index.mdwn` | `documentation/index.md` | `0830d17db2de4ee47db505640da3a917f83df76157e73ae36380b9d53ab427e7` | Sun Aug 17 00:09:43 2025 |
| `dports/TODO/index.mdwn` | `docs/dports/TODO/index.mdwn` | `dports/TODO.md` | `8de732b50bf444e47872c4c48f2bce17c67e63aa7d16a39620517e18111fa25a` | Thu Nov 25 18:34:10 2021 |
| `faq/FAQ-English.mdwn` | `docs/faq/FAQ-English.mdwn` | `faq/FAQ-English.md` | `2fddf486874ae19851af7c945e700df7134c943a4306bd0e1db075dc2dc2a37a` | Tue Jul 24 12:48:44 2018 |
| `handbook/Booting/index.mdwn` | `docs/handbook/Booting/index.mdwn` | `handbook/Booting.md` | `af1520f53f98e3364428182825a9f686ed5357b4fb8dc6cb62709fcb2e213796` | Sat Apr 11 03:57:29 2020 |
| `handbook/Configuration/index.mdwn` | `docs/handbook/Configuration/index.mdwn` | `handbook/Configuration.md` | `4ffb2ca3cce469414ff934904c6d9331bb98dbffee50be0fa19c9e48241731d2` | Tue Jul 24 12:48:44 2018 |
| `handbook/ConfigureKernel/index.mdwn` | `docs/handbook/ConfigureKernel/index.mdwn` | `handbook/ConfigureKernel.md` | `d74907fcf38b1eeb8fbf245c49ad53d1adde904499b0a839149aca2397d560cb` | Tue Aug 13 05:59:45 2024 |
| `handbook/environmentquickstart/index.mdwn` | `docs/handbook/environmentquickstart/index.mdwn` | `handbook/environmentquickstart.md` | `fb5043c9f6852a4dcc37b48cfa6419c4cd74803e3df7b2ffbd083702ae729569` | Tue Jun  2 08:29:49 2020 |
| `handbook/index.mdwn` | `docs/handbook/index.mdwn` | `handbook/index.md` | `6169e995dcc5eb281eddb0b5b5c336952bea8033db2d0c16036c8d0655176682` | Tue Aug 13 05:59:45 2024 |
| `handbook/Installation/index.mdwn` | `docs/handbook/Installation/index.mdwn` | `handbook/Installation.md` | `fb20f7428d7ea43f8425cc1dfe4f80ba664bc4618fa161930c697df9307aecdc` | Wed Feb  8 00:52:28 2023 |
| `handbook/introduction/index.mdwn` | `docs/handbook/introduction/index.mdwn` | `handbook/introduction.md` | `1ac6d70fa01e661a321fb6f97ba4521c6937dca6963e8df105fc89112d6ecba0` | Tue Jul 24 12:48:44 2018 |
| `handbook/Jails/index.mdwn` | `docs/handbook/Jails/index.mdwn` | `handbook/Jails.md` | `3da56357e9bd12fb66348ccbd0ac869e535fe7f0a4fa55e566c576d508b0e897` | Wed Jul  1 04:58:32 2020 |
| `handbook/RunSecureBrowser/index.mdwn` | `docs/handbook/RunSecureBrowser/index.mdwn` | `handbook/RunSecureBrowser.md` | `a78cfdfce78312319a5a1ff939a96304c83c1e6667b1b0cb681c0164e92583e2` | Tue Jul 24 12:48:44 2018 |
| `handbook/Security/index.mdwn` | `docs/handbook/Security/index.mdwn` | `handbook/Security.md` | `b6e58b924702b5489bca8af3747963d0e05f4e163eb0b0b39bb5397cc1fd3803` | Tue Jul 24 12:48:44 2018 |
| `handbook/SpecificMachineConfig/index.mdwn` | `docs/handbook/SpecificMachineConfig/index.mdwn` | `handbook/SpecificMachineConfig.md` | `32f5b04182b9630c1ec6c44c4adf859b118adffadae64173062473907fe0e35f` | Sun Sep  2 19:27:53 2018 |
| `handbook/UnixBasics/index.mdwn` | `docs/handbook/UnixBasics/index.mdwn` | `handbook/UnixBasics.md` | `d03491896a3a374cb52c5b01d511d3e220616e02084f35b5fee124e63090c439` | Sat Jun  8 08:12:27 2024 |
| `handbook/Upgrading/index.mdwn` | `docs/handbook/Upgrading/index.mdwn` | `handbook/Upgrading.md` | `abc380a3efe0ca9180bddd3242d6131b3cacd6933acb3d1ca1d28b5f91998d05` | Fri Jul 23 00:41:47 2021 |
| `handbook/Users/index.mdwn` | `docs/handbook/Users/index.mdwn` | `handbook/Users.md` | `639a8bd614257eb52008fb9322ce64371807ef62a0018a00176c0bb0458ec667` | Tue Jul 24 12:48:44 2018 |
| `handbook/vkernel/index.mdwn` | `docs/handbook/vkernel/index.mdwn` | `handbook/vkernel.md` | `168989816e02aae26c1069f22dc95bdf03cb2ad66d71a25226882bd4636bac93` | Tue Jul 24 12:48:44 2018 |
| `handbook/X/index.mdwn` | `docs/handbook/X/index.mdwn` | `handbook/X.md` | `db589fd32bff8b42f90d61e72a59e7f13f00db73f4e26d48cd50426648f87e9a` |  |
| `how_to_get_to_the_desktop/index.mdwn` | `docs/how_to_get_to_the_desktop/index.mdwn` | `how_to_get_to_the_desktop.md` | `f3d3687e3bc6a05ac57389063c62b97cc70653bfa9d455e4721e93c6c49c8f0e` |  |
| `howtos/DPortsContributions/index.mdwn` | `docs/howtos/DPortsContributions/index.mdwn` | `howtos/DPortsContributions.md` | `b79ef429d83c2711100a2528b9e44bcf373350cd1289ef299f9dc89b5b62a926` | Sat Apr 25 11:46:27 2026 |
| `howtos/DPortsUsage/index.mdwn` | `docs/howtos/DPortsUsage/index.mdwn` | `howtos/DPortsUsage.md` | `13867168dcf9bf2c4f5cb37bb46ae52b30801b7838c2d9d3c034e394d0495dd5` | Fri Oct  3 15:19:36 2025 |
| `howtos/hammer-pfs-slave-mirroring/index.mdwn` | `docs/howtos/hammer-pfs-slave-mirroring/index.mdwn` | `howtos/hammer-pfs-slave-mirroring.md` | `706c12413d2cba31dc03bd4eff53a888ab27bc1910c54d02feed9bf5442f5af0` | Fri Jul 23 00:48:35 2021 |
| `howtos/How_to_mirror_DragonFly_with_Git/index.mdwn` | `docs/howtos/How_to_mirror_DragonFly_with_Git/index.mdwn` | `howtos/How_to_mirror_DragonFly_with_Git.md` | `6456affa3ed57e30edaf1624935b08f0c683da232752b31efca1a52cde3d1070` | Tue Dec 14 06:08:20 2010 |
| `howtos/HowTo_Develop_Kernel_Modules.mdwn` | `docs/howtos/HowTo_Develop_Kernel_Modules.mdwn` | `howtos/HowTo_Develop_Kernel_Modules.md` | `43f2188a544d6dcd468107e0dca3068a9dad0428fa7578d2796ba69fd2344c55` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowTo_dma_gmail.mdwn` | `docs/howtos/HowTo_dma_gmail.mdwn` | `howtos/HowTo_dma_gmail.md` | `5ea5e42a1b15beb1a0c4e31711658452050c4c0efc38b768ffffd5c490f3513a` | Tue Jul 24 12:48:44 2018 |
| `howtos/howto_reinstall_hammer/index.mdwn` | `docs/howtos/howto_reinstall_hammer/index.mdwn` | `howtos/howto_reinstall_hammer.md` | `afe8465c685aa292967c6481dd8e7e3b28c87ef7eb922b934e48b341bdfe081a` | Sun May 23 06:22:47 2010 |
| `howtos/HowToBuildKernelFromLiveCD.mdwn` | `docs/howtos/HowToBuildKernelFromLiveCD.mdwn` | `howtos/HowToBuildKernelFromLiveCD.md` | `884b96bb2827ad524b5d194a83d410815b568a1351f20999aaf3b0ed54b97988` | Sun May 23 06:22:47 2010 |
| `howtos/HowToCreateACoreDump.mdwn` | `docs/howtos/HowToCreateACoreDump.mdwn` | `howtos/HowToCreateACoreDump.md` | `2b1bdc1588ae869565cd20aa29bcf5dc81ed7bd888744b544711b272aabf6bdc` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowToDebugVKernels/index.mdwn` | `docs/howtos/HowToDebugVKernels/index.mdwn` | `howtos/HowToDebugVKernels.md` | `2fc6654e0d33dc1b372a321f0b1734efceb6615e22be3fb858dc00b58ca2284a` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowToDevice.mdwn` | `docs/howtos/HowToDevice.mdwn` | `howtos/HowToDevice.md` | `ca046a0531773950fc761018df400b20ee858351d8b3fc0f948a97dd60428696` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowToFilteringBridge.mdwn` | `docs/howtos/HowToFilteringBridge.mdwn` | `howtos/HowToFilteringBridge.md` | `b37fb5f20781933007514e56c892f1835ff90c484ae4bd5f167508ccf1787a5e` | Sun May 23 06:22:47 2010 |
| `howtos/HowToFirefoxandFlashplayer.mdwn` | `docs/howtos/HowToFirefoxandFlashplayer.mdwn` | `howtos/HowToFirefoxandFlashplayer.md` | `91ed700c5f640e0f4e3ae880ce6f64073fb185837c726d23f199d621a87ffd67` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowToFromcvs.mdwn` | `docs/howtos/HowToFromcvs.mdwn` | `howtos/HowToFromcvs.md` | `08d471961720c1d218a6099653c343f6ff3f5066d0efc493490d70c755c3bdbd` | Wed Mar 10 16:52:12 2010 |
| `howtos/HowToInstallingMPD.mdwn` | `docs/howtos/HowToInstallingMPD.mdwn` | `howtos/HowToInstallingMPD.md` | `d5b7397c438902d644435345322c3cb742087412b8e6ca37e11ee9d52bf3a5ec` | Sun May 23 06:22:47 2010 |
| `howtos/HowToKde.mdwn` | `docs/howtos/HowToKde.mdwn` | `howtos/HowToKde.md` | `5e99b1f3ce73cf0fa731e332af12f933ce6fc2b565ead1f32f2a0d5765ad18fd` | Sun May 23 06:22:47 2010 |
| `howtos/HowToKvmGuest/index.mdwn` | `docs/howtos/HowToKvmGuest/index.mdwn` | `howtos/HowToKvmGuest.md` | `3c057035a2a82131e7be13ad8812b7a7121ce321c89883d3497ad36310ffe4a4` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowToMountWindowsShares.mdwn` | `docs/howtos/HowToMountWindowsShares.mdwn` | `howtos/HowToMountWindowsShares.md` | `0ad01ec64e703d655a7c3c8fec1873632d5c214d31cdc0a7ba38223adace7888` | Sun May 23 06:22:47 2010 |
| `docs/howtos/howtomovevmwaredisk/index.mdwn` | `docs/docs/howtos/howtomovevmwaredisk/index.mdwn` | `howtos/howtomovevmwaredisk.md` | `cf4c74c8849adf86c1654ca4566beffb62c69d25fba8e633c0d22b57df443391` | Tue Jul 24 12:48:44 2018 |
| `howtos/howtonewkerneldeveloper/index.mdwn` | `docs/howtos/howtonewkerneldeveloper/index.mdwn` | `howtos/howtonewkerneldeveloper.md` | `cec2c7aea10a5648fe8976a5e4786dea41f12a5f073d2027c1d2c4dfcb5c5c89` | Sun May 23 06:22:47 2010 |
| `docs/howtos/HowToPF6and4/index.mdwn` | `docs/docs/howtos/HowToPF6and4/index.mdwn` | `howtos/HowToPF6and4.md` | `9d7c0de5b8185c52c32b5c678aa7256121f50beff0e6c90ed910ee9d8c0eb777` | Tue Jul 24 12:48:44 2018 |
| `howtos/howtoporttodragonfly/index.mdwn` | `docs/howtos/howtoporttodragonfly/index.mdwn` | `howtos/howtoporttodragonfly.md` | `0ab9c2dc2e0e8f564a7a18ce13b4d9bd02ebb75c14c64946639aef6cc6d7cf21` | Tue Jul 24 12:48:44 2018 |
| `docs/howtos/howtorecoverdataonhammerfs/index.mdwn` | `docs/docs/howtos/howtorecoverdataonhammerfs/index.mdwn` | `howtos/howtorecoverdataonhammerfs.md` | `0f5f1e0fcf35ff048741e29d28bc30279214c30e18f0158933aa644ea2b1e4f1` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowToSetupATFTPServer.mdwn` | `docs/howtos/HowToSetupATFTPServer.mdwn` | `howtos/HowToSetupATFTPServer.md` | `e40357a0743d992657d0f509559327c446ba7ccaccecc206cfb29d21dcb473b8` | Tue Jul 24 12:48:44 2018 |
| `howtos/HowToSetUpIpw2200.mdwn` | `docs/howtos/HowToSetUpIpw2200.mdwn` | `howtos/HowToSetUpIpw2200.md` | `b80e574d5375794e71d0db75495a83e24f6a35d61b1570dcb49830704b94f12d` | Tue Jul 24 12:48:44 2018 |
| `docs/howtos/howtoslide/index.mdwn` | `docs/docs/howtos/howtoslide/index.mdwn` | `howtos/howtoslide.md` | `8fd3598c33267aa851a615b2976644d8292f49dbdd9abc4a60dd8d16353bf32c` | Tue Jul 24 12:48:44 2018 |
| `docs/howtos/howtosoftwareraid/index.mdwn` | `docs/docs/howtos/howtosoftwareraid/index.mdwn` | `howtos/howtosoftwareraid.md` | `6b97a6e3a8267a6957facfaebf2c06253a314a62ca2575dd425ba44cfb0b6999` | Wed May 20 14:08:28 2020 |
| `howtos/HowToStressTest.mdwn` | `docs/howtos/HowToStressTest.mdwn` | `howtos/HowToStressTest.md` | `c70b4203af904c735bdad494b37c3aa15ff5d41ad860240c03438c46b90eabf0` | Sun May 23 06:22:47 2010 |
| `docs/howtos/HowToUseUHIDD/index.mdwn` | `docs/docs/howtos/HowToUseUHIDD/index.mdwn` | `howtos/HowToUseUHIDD.md` | `56542efb256becda56840018ba1812ed391143e89c6c15d411fa9c65949b13b9` | Sun Aug 17 00:49:02 2025 |
| `howtos/HowToVMwarePlayer.mdwn` | `docs/howtos/HowToVMwarePlayer.mdwn` | `howtos/HowToVMwarePlayer.md` | `e7ef68edb60b947cd0e904ab98647a0a1bc9b6d63e5ea9190440d3f59cc75445` | Sun May 23 06:22:47 2010 |
| `docs/howtos/kvmguest/index.mdwn` | `docs/docs/howtos/kvmguest/index.mdwn` | `howtos/kvmguest.md` | `929ceecc250af2d59f4c2e344152d716cbc7672b59791ce807cd61b9b7c6defa` | Thu Feb 24 01:41:43 2022 |
| `docs/howtos/nvmm/index.mdwn` | `docs/docs/howtos/nvmm/index.mdwn` | `howtos/nvmm.md` | `0c8eeb760e7658a9a77b5ff52eeff7b991813a4687f6a67bf7180bc8138c3fa0` | Fri Dec 31 18:52:43 2021 |
| `howtos/swapcache/index.mdwn` | `docs/howtos/swapcache/index.mdwn` | `howtos/swapcache.md` | `3a93ea59fd46c10d0f28bf65e21955239499cb1d89fb7f7abd70c6b5abd87cfd` | Tue Jul 24 12:48:44 2018 |
| `docs/howtos/WebBrowsers/index.mdwn` | `docs/docs/howtos/WebBrowsers/index.mdwn` | `howtos/WebBrowsers.md` | `13a1f755b189f37cbb65d345269e68773d08e1db487af03add19536a24db1a2f` | Fri Dec 20 17:20:01 2019 |
| `docs/newhandbook/serial_communications/index.mdwn` | `docs/docs/newhandbook/serial_communications/index.mdwn` | `newhandbook/serial_communications.md` | `871ebd61b6a9e8c1aeb36954cc341e1b278e9ee69e1db26c3c8535dc2d0b9201` | Tue Jul 24 12:48:44 2018 |
| `docs/newhandbook/WirelessNetwork/index.mdwn` | `docs/docs/newhandbook/WirelessNetwork/index.mdwn` | `newhandbook/WirelessNetwork.md` | `342278a565a28ee473bfa05ef3f7f97f1d40608c0934dc89fccb951055c45fe3` | Thu Aug  2 14:13:26 2018 |
| `real_time_backup_server_for_microsoft_windows__44___linux__44___bsd_and_mac_os_x_clients/index.mdwn` | `docs/real_time_backup_server_for_microsoft_windows__44___linux__44___bsd_and_mac_os_x_clients/index.mdwn` | `real_time_backup_server_for_microsoft_windows__44___linux__44___bsd_and_mac_os_x_clients.md` | `18d83ca8eab819fd182ff4d8a0f5ba7144d0a15b44eeb4f15c9c04565e2b4630` | Tue Dec 14 06:08:20 2010 |
| `supportedhardware/index.mdwn` | `docs/supportedhardware/index.mdwn` | `supportedhardware.md` | `961943eb6a9ced2399795239ce39c9db9902d5a5e2d9846443db01abfd4f169f` | Thu Jan  4 07:53:59 2024 |
| `user/Comparison_with_Linux.mdwn` | `docs/user/Comparison_with_Linux.mdwn` | `user/Comparison_with_Linux.md` | `f5fbad129c2dff9169182e2127a841915e18133ee62f84da7fe048cf6e73ca12` | Mon Feb 27 12:16:47 2023 |
| `user/ContribSoftware.mdwn` | `docs/user/ContribSoftware.mdwn` | `user/ContribSoftware.md` | `f077b191abdce0566993072d756fbe4813f943110985504a0ab8dd5865d0d976` | Tue Jul 24 12:48:44 2018 |
| `user/DebugKernelCrashDumps.mdwn` | `docs/user/DebugKernelCrashDumps.mdwn` | `user/DebugKernelCrashDumps.md` | `54adb3976e99919f0446122f9e20536f0677836b49a8119e027d317672a05d1e` | Tue Jul 24 12:48:44 2018 |
| `user/DragonFlyOnLaptops.mdwn` | `docs/user/DragonFlyOnLaptops.mdwn` | `user/DragonFlyOnLaptops.md` | `4565e02fcb0b3037accbe3f2e7d2d98ffe49f32b44f4113de3e6a19b8609905d` | Sat Jun  8 08:14:27 2024 |
| `user/GlossaryOfTerms.mdwn` | `docs/user/GlossaryOfTerms.mdwn` | `user/GlossaryOfTerms.md` | `7d0b85dc56356e7df8e9dc0c97a00f9a1b77ec280c9b4b1413ca40c753fcaf64` | Tue Jul 24 12:48:44 2018 |
| `user/Powersave.mdwn` | `docs/user/Powersave.mdwn` | `user/Powersave.md` | `fe315cdf2a20ac60283d5a6f7008c9ed48fe59ac683d88eabc7047a268576904` | Mon Jan 14 09:21:45 2019 |

