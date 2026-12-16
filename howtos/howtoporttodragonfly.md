# 如何移植到 DragonFly

本页旨在提供一些有用信息，帮助你把应用移植到 DragonFly 操作系统。该系统使用 NetBSD Packages Collection（pkgsrc）管理应用移植。要成功完成此任务，需要具备该集合、GNU 开发工具以及可能 imake 的基础知识。更多信息与这些工具的参考见下文“参考”一节。

本文重点介绍为 pkgsrc 集合制作的应用。但许多信息对只想把应用移植到 DragonFly、没有特定上下文的读者也有用。

## 准备工作区

用 pkgsrc 移植软件有两种方式：

- 向 pkgsrc 添加新软件包。
- 修改现有软件包。

两种情况下，开始移植前都必须把软件包源代码解压到工作目录。修改原应用的源文件时，其原始文件会以 “.orig” 扩展名保存。本文后面会介绍的工具 mkpatches 会以原始文件为基础创建补丁。请注意，*带 .orig 扩展名的版本必须始终是原始发行包的版本*。

### 添加新软件包

[从零创建新的 pkgsrc 软件包](http://www.netbsd.org/docs/pkgsrc/creating.html)页面给出了向 pkgsrc 集合添加新应用的主要步骤。该教程写得很好，总结了创建新软件包所需的主要步骤。

### 修改现有软件包

假设你想修改 pkgsrc 集合中的应用 foo/bar。首先进入其在 pkgsrc 中的专用目录，并运行：

    cd /usr/pkgsrc/foo/bar
    bmake patch

这会恢复先前所做的更改，这是移植的良好起点。也可以不带选项使用 bmake 命令尝试立即进行第一次编译。但你可能需要先更改一些文件，例如 GNU 脚本。

假设集合中的 bar 应用版本为 1.0。进入刚解压的源代码目录：

    cd /usr/pkgobj/bootstrap/work/pkgsrc/foo/bar/work/bar-1.0

瞧，你准备好了！现在可以开始移植源代码。

## 使用 GNU 开发工具

如果要移植的应用使用 autoconf 等 GNU 工具，应首先查看 GNU 脚本。我们先简要介绍这些工具，然后介绍为适配 DragonFly 而需要的一些修改。

### GNU 工具简介

GNU 提供一系列非常流行的工具，旨在帮助 C 与 C++ 跨平台应用开发。这些工具是 Autoconf、Automake 与 Libtool。它们可以独立运行，也可以高度集成。

共同使用它们可能并不容易掌握。在线免费的 GNU Autobook（见参考部分）可以帮助你找到方向。

简而言之，开发者定义以下文件：

- Makefile.am 与 config.h（automake），用于生成 Makefile.in 文件。
- configure.ac（autoconf），用于生成 configure 脚本。

aclocal 工具生成文件 aclocal.m4，其中包含 configure 脚本的依赖。它通常在其他工具之前运行。autoconf 生成的 configure 脚本又会从其他生成文件（如 Makefile.in）生成 makefile。因此文件生成有几个层次。

第一层生成称为引导（bootstrap，见 Bootstrap 一节）。该过程在当前构建目录中生成一组文件与目录。例如在 DragonFly 2.8 中，默认生成的文件是：

    autom4te.cache/
    .deps/
    configure
    missing
    Makefile.in
    install-sh
    depcomp
    config.sub
    config.guess
    aclocal.m4

移植应用时，通常不必重新生成这些文件与目录。只需调整 Makefile 与 configure 文件。但偶尔别无选择。以下各节尝试给出一些线索。

### 编辑 configure、config.guess 与 config.sub

运行 configure 脚本时，会创建适合宿主平台的设置。如果 DragonFly 不在受支持系统列表中，我们需要添加它。

默认使用 uname -m 命令检测宿主平台。在我们的情况下，它会返回 DragonFly 标签。host_os 变量会在此值之后定义，形式为 “dragonflyX”（X 是宿主系统版本，例如 2.8）。configure 脚本随后用此信息定义 OSARCH。开始移植的一个好位置是添加以下定义：

    case "${host_os}" in
         […]
         dragonfly*)
         OSARCH=DragonFly
         ;;

host_os 变量通常通过运行 config.guess 生成。也可以使用 configure 脚本的 “build” 选项显式定义。

然后可以继续搜索脚本以定位：

- 包含 `case "$host_os"` 的其他位置。
- “BSD” 字符串的出现处。
- 对其他 BSD 系统（例如 NetBSD）所做的更改。如果软件已被移植到这些系统之一（情况往往如此），这可以让你快速找到 DragonFly 所需的许多修改。当然，不能想当然。

理想情况下，你应审查整个 configure 脚本，确保做出所有必要更改。有些人更喜欢反复试验，先改明显的地方，然后积极测试结果。

config.guess 文件可能也需要审查。但该脚本的最新版本已把 DragonFly 纳入受支持系统。例如在 DragonFly 2.8 上运行它会返回 *i386-unknown-dragonfly2.8*。

config.sub 文件包含 configure 脚本使用的一组子例程。如果该文件不是符号链接，也可能需要更改。但 DragonFly 系统已默认包含在其中，尽管实现可能较简单。

审查 GNU 脚本时，DragonFly 有一个特别之处：某些配置脚本会这样收集所有类 BSD 系统：

    case "$uname" in
            *BSD*)
    […]
    esac

在我们的情况下，uname 会包含字符串 DragonFly，没有 “BSD” 后缀。应搜索此模式，并在序列之后显式添加 DragonFly：

    case "$uname" in
            *BSD*|DragonFly)
    […]
    esac

你可能想通过把 host_os 与 OSARCH 等变量强制为 “DragonflyBSD” 来解决此问题。但这可能比简单搜索 \*BSD 的出现处并应用必要更改更难。

### 重新生成 GNU 脚本

有时你可能想重新生成 GNU 脚本，而不仅是移植它们。执行此任务需要一些基础知识。没有这些知识的人可以参阅 GNU Autobook。我们在这里简要介绍该主题，给出一些基本信息并澄清一些难点。

#### Autoconf 兼容性

如前所述，autoconf 用于重新生成 configure 脚本。操作系统捆绑的版本并不相同。因此如果想完整重新生成应用的构建脚本，必须注意使用正确版本的 GNU 工具。

#### makefile.am 文件

该文件包含生成 Makefile.in 文件所需的宏，后者又生成 makefile。automake 工具定义了自己的语法。它可以从一个小型 makefile.am 脚本生成复杂且可移植的 makefile。

#### configure.ac 或 configure.in 文件

该文件包含生成 configure 脚本所需的宏。这些是 m4 宏，运行 autoconf 时会生成 shell 脚本。对该文件所需的更改与为 configure 脚本本身提议的类似。

#### Bootstrap

旨在重新生成所有 GNU 构建文件的过程称为 *bootstrap*。某些 Port 附带同名脚本。它按正确顺序运行所有必需工具。典型情况会定义以下序列：

    aclocal \
    && automake --gnu --add-missing \
    && autoconf

### 以 FreeBSD 为构建目标进行编译

由于 DragonFly 是 FreeBSD 的分支，许多人使用 FreeBSD 构建目标来构建其 Port。虽然有时效果不错（例如 PostgreSQL），但这有风险，因为与 FreeBSD 的编译兼容性并非 DragonFly 的目标之一。因此必须预料到这种捷径会随时间越来越不可用，或者可能生成优化不佳的二进制。

在该方法仍有效的情况下，GNU 脚本仍可能需要更改。如前所述，脚本有时会通过 “\*BSD” 字符串捕获所有 BSD 变体。此时如果不做最小更改，最终结果可能不完全符合 FreeBSD 的预期。

## 使用 imake 与 xmkmf

可以说，imake 与 xmkmf 可视为面向希望开发可移植应用的人的旧构建工具。这些工具为古老的 X Window System 及其应用设计，后者本身被移植到许多操作系统，包括 UNIX®、BSD 家族、GNU/Linux、AIX®、Solaris® 与 Windows®。本节简要介绍这些构建工具，因为它们已逐渐被 GNU 构建工具取代。

X Window 通常附带 lib/X11/config 目录，其中包含用于 xmkmf 的宏文件。该目录包含扩展名为 \*.cf、\*.tmpl 与 \*.rules 的文件。

- \*.cf 文件包含宿主特定设置。X Window 通常附带 DragonFly.cf 文件。
- \*.rules 文件定义实现 Imakefile 中可用规则的宏。
- \*.tmpl 文件包含定义编译选项的模板。

与 GNU automake 一样，这些宏用于为承载 X Window System 的操作系统生成 makefile。xmkmf 的正常过程是定义 Imakefile 文件，然后运行 xmkmf 构建 makefile。该工具又会调用 imake，后者是 make 工具的 C 预处理器接口。xmkmf 会用适合 DragonFly 的参数调用 imake。

以 -a 选项执行 xmkmf 时，它会自动运行 make Makefiles、make includes 与 make depends。

一个简单的 Imakefile 示例：

    BINDIR = /usr/local/bin

    .SUFFIXES: cpp

    CXXEXTRA_INCLUDES = -I. -I.. -I/usr/pkg/include
    LOCAL_LIBRARIES = -L/usr/pkg/lib
    EXTRA_LIBRARIES = $(XMLIB) $(XTOOLLIB) $(XLIB) $(XMULIB) $(XPMLIB)
    CXXDEBUGFLAGS = -O2 -g

    HEADERS = bar.h
    SRCS = bar.cpp
    OBJS = bar.o

    ComplexCplusplusProgramTarget(bar)

注意 Imakefile 与 makefile 的相似性。可以把 Imakefile 看作带宏的 makefile。

在上例中，ComplexCplusplusProgramTarget 宏根据其前面的参数定义生成 C++ “bar” 二进制的规则。注意参数 .SUFFIXES 表示源文件将使用 “.cpp” 扩展名。

在 DragonFly 中，安装 devel/imake 软件包即可使用 imake 与 xmkmf。更多信息见参考部分的链接。

## 编辑代码

要让程序适配 DragonFly，可以使用用于标识 DragonFly 系统的定义，或使用 GNU 工具生成的定义。

### DragonFly 定义

理想情况下，应完整审查应用代码，确保其使用适合 DragonFly 的函数与算法。

事实上，最常用的方法大概是尝试编译、在失败时修正代码，并测试最终结果。代码适配 DragonFly 后可能如下：

    #if defined(__DragonFly__)
        /* DragonFly 特定代码 */
    #elif
        /* 其他系统的代码 */
    #endif

最初的更改可能是扫描其他 BSD 变体（如 FreeBSD 或 NetBSD）的定义。我们经常在代码树中看到这种语法：

    #if defined(__OpenBSD__) || defined(__NetBSD__) || defined(__FreeBSD__) || defined(__Darwin__) || defined(__DragonFly__)
    #include <fcntl.h>
    #include <net/route.h>
    #endif

### GNU 工具定义

移植代码可以侧重于识别可用函数，而不是识别宿主系统。典型情况是 bcopy 函数，在 BSD 衍生系统上通常代替 strcpy 使用。代码可能不引用宿主系统，而如下所示（来自 GNU Autobook）：

    #if !HAVE_STRCPY
    #  if HAVE_BCOPY
    #    define strcpy(dest, src)   bcopy (src, dest, 1 + strlen (src))
    #  else /* !HAVE_BCOPY */
         error no strcpy or bcopy
    #  endif /* HAVE_BCOPY */
    #endif /* HAVE_STRCPY */

这在代码层面保证了某种系统间兼容性。不幸的是，这种方法使用不多，给移植者带来更多工作。

### BSD4.4 遗产

许多开发者不知道，曾为 BSD4.4 及其衍生系统（如 DragonFly、FreeBSD 与 NetBSD）创建了一个 BSD 定义。该定义用法如下（来自 pkgsrc 开发者指南）：

    #include <sys/param.h>
    #if (defined(BSD) && BSD >= 199306)
    /* BSD 特定代码 */
    #else
    /* 非 BSD 特定代码 */
    #endif

维护 pkgsrc 的 NetBSD 小组推荐使用该定义。事实上它很少被使用。就 DragonFly 而言，该定义已不存在。因此不得使用它。

## 为 pkgsrc 打补丁

理想情况下，对 DragonFly 的移植应始终在项目层面进行。但现实中，在 pkgsrc 层面修改应用更快更容易。

pkgsrc 在*软件包目录*（默认 `/usr/pkgsrc/<category>/<package>`）中包含构建软件包所需的补丁与一些基本信息。

`pkgtools/pkgdiff` 工具套件有助于创建与更新软件包补丁。通过从软件包目录调用

        bmake patch

把源代码解压到*工作目录*（默认 `/usr/pkgobj/bootstrap/work/pkgsrc/<category>/<package>/work/`）。必要时获取源代码、解压并应用现有 pkgsrc 补丁，把未打补丁的文件以 `.orig` 扩展名保存在工作目录中。

要创建新补丁，请把原始文件复制一份并保留相同的 `.orig` 扩展名。如果它已存在，就保持原样——不要覆盖或更改 `.orig` 文件，否则补丁以后将无法应用！你可以使用 `pkgdiff` 套件中的 `pkgvi` 自动化此操作。

可以使用 `pkgdiff <file>` 预览补丁。要生成所有补丁，请从软件包目录（不是工作目录！）调用

        mkpatches

新补丁会保存到 `patches/` 目录，并备份之前的补丁集。对生成的补丁满意后，提交它们并更新补丁校验和：

        mkpatches -c
        bmake makepatchsum

也可以调用 `mkpatches -r` 恢复旧补丁。

现在清理并尝试重新构建软件包：

        bmake clean
        bmake

如果还有其他更改要添加，可以再次移除软件包并重复这些步骤。

## 向 pkgsrc 提交软件包

如果你打算把程序移植到 DragonFly 并希望分享工作，pkgsrc 是理想选择。首先要查询该应用是否已在集合中。如果不在，你可以自由添加工作并注册为 Port 维护者。

本节尝试提供一些向 pkgsrc 集合提交更改的最低限度指导。这些信息不完整，真正提交前请仔细查阅[提交与提交更改](http://www.netbsd.org/docs/pkgsrc/submit.html)页面。

源代码软件包可以通过 gtk-send-pr 软件包（pr=Problem Report）提交，或访问 [NetBSD Problem Report](http://www.netbsd.org/support/send-pr.html) 页面。pkgsrc 开发者指南关于该工具的说明总结如下：

“在问题报告表单中，category 应为 “pkg”，synopsis 应包含软件包名与版本号，description 字段应包含软件包的简短描述（COMMENT 变量或 DESCR 文件的内容即可）。uuencode 编码的软件包数据应放入 “fix” 字段。”——http://www.netbsd.org/docs/pkgsrc/submit.html#submitting-your-package

也可以把新软件包导入 pkgsrc-wip。更多信息见 <http://pkgsrc-wip.sourceforge.net/>。

## 参考

[The pkgsrc guide](http://www.netbsd.org/docs/pkgsrc/)

[The pkgsrc developer's guide](http://www.netbsd.org/docs/pkgsrc/developers-guide.html)

[pkgsrc on DragonFly](https://www.dragonflybsd.org/docs/howtos/HowToPkgsrc/)

[GNU autoconf](http://www.gnu.org/software/autoconf/)

[GNU automake](http://www.gnu.org/software/automake/)

[GNU libtool](http://www.gnu.org/software/libtool/)

[GNU “autobook”，即 “GNU AUTOCONF, AUTOMAKE, AND LIBTOOLS”，Gary V. Vaughan 著](http://sources.redhat.com/autobook/)

[imake](http://www.x.org/archive/X11R6.7.0/doc/imake.1.html)

[xmkmf](http://www.x.org/archive/X11R6.7.0/doc/xmkmf.1.html)

## 备注

|  |  |
| --- | --- |
|  | 以前，工作目录直接创建在 pkgsrc 目录下专用于移植应用的目录中。但为保持这些目录的完整性并能在其他卷上编译，工作文件已移到 /usr/pkgobj 下。 |
|  | 来源：<http://sources.redhat.com/autobook/autobook/autobook_50.html#SEC50>。“Copyright (C) 2000, 2006 Gary V. Vaughan。允许在任何媒介中逐字复制与分发整篇文章，前提是保留此声明。” |
|  | 来源：<http://www.netbsd.org/docs/pkgsrc/fixes.html#fixes.build.cpp>。Copyright © 1994-2007 The NetBSD Foundation, Inc. |
