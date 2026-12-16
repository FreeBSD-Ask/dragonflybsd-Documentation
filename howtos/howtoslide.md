# HAMMER 文件系统时间滑块工具

## 简介

本文旨在演示如何使用 Slider 工具浏览文件历史并恢复/撤销删除文件与目录。

## 安装 Slider

HAMMER 文件系统时间滑块工具可通过 DPorts 获取，因此可以用二进制包或从源码构建安装。

### 软件包

    # pkg ins slider

建议使用二进制软件包，因为 Slider 用 Ada 编写，需要 Ada 编译器——从源码构建该编译器可能要花相当长时间。

### Ports

如果希望从源码构建，可以考虑从二进制包安装 Ada 编译器：

    # pkg ins gcc-aux

不过此步骤可选。执行下一条命令时会自动构建它：

    # cd /usr/dports/sysutils/slider ; make install

### 验证 slider 已安装

    # rehash ; slider

    ===============================================
      HAMMER file system time slider utility 2.02
    ===============================================
           Copyright (C) 2014 John R. Marino


    Usage: slider file [save-target]
    -or-   slider existing-directory [save-target]

    This tool enables the user to browse through all available versions of the
    given file stored in HAMMER history, view differences between two versions,
    replace the current version with any previous version, restore a deleted file,
    and save any previous or deleted version to a new file.

    If slider is passed the path of an existing directory, the history of that
    directory will be searched for all deleted files and subdirectories that can
    be restored, along with the option to restore them.

## 常见的不成功消息

### 指定不存在且从未存在的文件

    # slider /root/nonexistant-file
    Error: There is no current file with that name, nor is has any trace of a
    deleted version of '/root/nonexistant-file' being found.

如果文件位于非 HAMMER 文件系统，或者 HAMMER 文件系统的历史被强制或按正常计划维护清除，也可能看到此错误。

### 指定存在但没有可用历史版本的文件

    # slider /var/log/slip.log
    Sorry, this file has no previous version available.

### 指定不包含已删除条目的现有目录

    # slider /home/marino
    Sorry, no deleted entries were detected in this directory.

Slider 会扫描目录中已删除文件或子目录的记录。即使找不到一条记录，也会出现上述消息。

## 浏览现有文件的历史版本

HAMMER 文件系统的默认行为是每天对伪文件系统做快照，然后删除未被现有快照捕获的所有版本。这意味着可恢复的版本包括夜间维护之前存在的所有版本，以及快照中存在的版本。常见情况是：一个频繁编辑的文件有几十个版本，而第二天列表缩减到只有几个版本。

### 获取有效事务列表

如果只想浏览历史版本，只需把现有文件路径作为唯一参数：

    # slider ~/.joe_state

如果找到历史版本，slider 会按列显示，必要时分页（会根据控制台大小调整）。

![版本历史](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/file-with-history.03.png "版本历史列表")

注意该列表可能比 “hammer history” 产生的短。这是因为每个版本都会检查是否为可读的有效 inode。遇到坏事务 ID 并不罕见，因此会为你过滤掉。

### 若被视为文本文件则查看文件

Slider 会预扫描现有文件版本，使用类似 “diff” 与 “svn” 的逻辑判断它是文本还是二进制文件。如果检测为文本文件，允许查看时去掉不可打印字符。操作方法：用方向键选择所需时间戳，按 “F1” 键。该菜单项对文本文件会高亮，对二进制文件则呈深灰色禁用。

![查看文件文本](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/file-with-history.02.png "查看历史版本内容")

文本文件会显示。上下方向键可用于翻页。如果文件长度超过一百个 80x22 页的等效量，会被截断。注意像 /usr/ports/INDEX-4 这种列数极多的文件因此只会显示几页。查看完毕按 “F4” 键。

### 查看历史版本之间的差异

可以查看任意两个版本（当前或历史）之间的差异，任一版本都可视为“原始”或“更改”。当前版本默认视为“原始”文件，以亮白色表示。蓝底显示的版本视为“更改”版本，可用方向键选择其他文件来更改。按 “\>” 键显示它们之间的 diff，按 “\<” 键显示反向 diff。

![查看 diff 文本](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/file-with-history.04.png "查看历史版本之间的差异")

diff 可以像内容一样分页浏览，按 “F4” 返回版本列表。

如果不希望在 diff 视图中包含文件当前版本，可以把另一个版本指定为“原始”。只需用方向键选择所需“原始”版本并按 “0”（零）键。该版本现在显示为亮白色，然后应用方向键指定新的“更改”文件用于 diff 视图。

![更改原始版本](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/file-with-history.05.png "指定新原始文件后的列表")

### 将历史版本恢复到新文件名

如果 slider 没有收到第二个参数（目标路径），它会把目标路径定义为原路径加 “.restored” 后缀。因此可以快速把文件历史版本的副本保存到可预测位置。只需选择所需版本并按 “F3” 键保存。

![保存为 .restored](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/file-with-history.06.png "将历史版本保存到默认位置的确认界面")

会显示文件将保存到哪里。要取消，按 “F4” 键；否则按 “F1” 保存文件并退出 Slider。在控制台中会看到类似下面的成功界面，但在终端模拟器中它可能在看到之前就消失。

![保存成功](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/file-with-history.07.png "成功界面")

### 将历史版本恢复到当前文件

如果想把指定文件还原为较早版本，只需选择 “F2”（保存）选项。会看到类似的确认与成功界面，随后 Slider 退出。

## 扫描目录以完整恢复已删除目录

假设父目录存在，就可以完整恢复已删除目录。为此，把父目录名传给 slider，它会扫描该目录中已删除条目（文件与子目录）并在找到时显示：

    # slider /usr

![扫描目录](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/scan-dir.01.png "已扫描目录中的删除条目")

目录以青色显示，前缀为 @@0x 与 16 位十六进制数。文件以浅灰色显示，无前缀。

要恢复最后已知目录，请用方向键高亮它，然后按 “F1” 或 “Enter” 键。

![已删除目录信息](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/scan-dir.02.png "已删除目录信息")

会显示信息界面，表明你选择了已删除目录及其时间戳。该时间应与目录被删除的时间匹配。此时可以选择查看内容、恢复目录或退出。

### 查看已删除目录的内容（仅静态列表）

按 “F1” 键看看内容：

![已删除目录内容](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/scan-dir.03.png "已删除目录内容")

目录可分页浏览。不能浏览其中的文件或子目录，只是静态视图。按 “F4” 返回信息界面。

### 将完整目录恢复到原始位置

如果希望恢复到原始位置，选择 “F2” 选项。通过确认界面后，整个目录会恢复到之前所在位置。

### 将完整目录恢复到默认位置

如果希望恢复到默认的 “.restored” 位置，选择 “F3” 选项并确认恢复即可。

### 将完整目录恢复到指定位置

假设想把该目录恢复到我的主目录。我会这样执行 slider：

    # slider /usr /home/marino/old-ports.backup

然后选择 “ports.old” 目录并按 “F3” 按钮。现在确认界面如下：

![恢复位置确认](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/scan-dir.04.png "指定恢复位置的确认")

此时选择 “F1” 完成恢复，或 “F4” 返回上一界面。

## 扫描目录以恢复已删除文件

如果已经确切知道要恢复的文件名，可以直接输入。但如果不知道文件名、不确定拼写，或忘了目录里有什么，请扫描父目录并查看：

    # slider /usr/ports/lang

![含已删除文件的扫描目录](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/scan-dir.05.png "含已删除文件与子目录的目录扫描")

好，这个目录里既有目录也有一个文件。

### 从目录扫描查看已删除文件的内容

如果已删除文件是文本文件，查看内容很容易。按 “F1” 或 “Enter” 选择该文件……

![已删除文件信息](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/scan-dir.06.png "已删除文件信息")

……会看到所选对象是文件、何时被删除以及是否可查看。如果是二进制文件，只能退出或恢复它。如果是文本文件，可以查看！

![查看已删除文件](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/scan-dir.07.png "从目录扫描查看已删除文件的示例")

和之前一样，可分页查看文本文件，按 “F4” 从视图返回。

### 将文件恢复到原始位置

在信息界面选择 “F2”，并用 “F1” 确认，把已删除文件的最后版本恢复到原始位置。

### 将文件恢复到默认位置

假设只给 Slider 传了一个参数，选择 “F3” 并使用默认 “.restored” 位置，按 “F1” 确认。

### 将文件恢复到指定位置

用两个参数调用 slider，第一个是父目录路径，第二个是文件恢复目标路径。然后从列表选择文件，按 “F3” 键，并用 “F1” 键确认。

## 撤销删除现有目录中的文件（已知文件名）

如果知道已删除文件的完整路径，可以直接传给 Slider：

    # ls -al /usr/local/etc/col*
    ls: No match.
    # slider /usr/local/etc/colord.conf

如果 Slider 认为可以恢复该文件，会看到类似界面：

![找到已删除文件](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/deleted.01.png "Slider 确认存在该名称文件的历史")

和之前一样，只考虑一个版本，即最后已知版本。可以恢复它或离开。最简单的做法是按 “F2” 把文件恢复到原位置：

选择 “F2”（保存）时，Slider 甚至不会要求确认，直接执行！选择 “F3” 时，会显示确认界面，具体取决于是否指定了目标路径。

![已撤销删除的文件](../assets/external/leaf.dragonflybsd.org/_marino/slider-img/deleted.02.png "Slider 无需确认即撤销删除文件")

成功了！

    # ls -al /usr/local/etc/col*
    -rw-r--r--  1 root  wheel  1330 Jan 16 17:25 /usr/local/etc/colord.conf

## 报告 Slider 问题或提供反馈

报告 slider 问题、缺陷或提供反馈的最佳位置是 https://github.com/jrmarino/Slider/issues

也可以放在 DragonFly 邮件列表、DPorts issues 或 DragonFly 缺陷跟踪器，但效果较差。

享受 Slider 吧！
