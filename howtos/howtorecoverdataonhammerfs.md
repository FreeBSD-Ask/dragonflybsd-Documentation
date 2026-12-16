# 如何恢复 HAMMER 文件系统上的数据

## 简介

本文旨在向读者演示如何在 HAMMER 文件系统上恢复数据（文件/目录）。还会介绍如何调整历史保留。

## 获取文件的历史记录

要获取文件的所有历史记录，我们使用 hammer 工具的 **history** 命令，把文件名作为参数。

    # echo "Hello" > test
    # hammer history test
    test    0000000110d66ec3 clean {
       0000000110d6e970 04-Jan-2011 15:36:38
    }

    # echo "world" >> test
    # hammer history test   
    test    0000000110d66ec3 clean {
       0000000110d6e970 04-Jan-2011 15:36:38
       0000000110d6e9d0 04-Jan-2011 15:37:09
    }

    # echo "some more data" >> test
    # hammer history test
    test    0000000110d66ec3 clean {
       0000000110d6e970 04-Jan-2011 15:36:38
       0000000110d6e9d0 04-Jan-2011 15:37:09
       0000000110d6ea10 04-Jan-2011 15:37:40
    }

你可能想知道这些奇怪的十六进制数字是什么：

       0000000110d6e970
       0000000110d6e9d0
       0000000110d6ea10

它们是事务 ID。事务 ID 是 HAMMER 文件系统用来引用历史文件或目录数据的 64 位十六进制数。恢复文件到先前版本时需要它们。

## 恢复文件

要把文件恢复到先前版本，我们使用 **undo** 工具。例如，把测试文件恢复到上一节创建的先前版本。

    # hammer history test
    test    0000000110d66ec3 clean { 
       0000000110d6e970 04-Jan-2011 15:36:38
       0000000110d6e9d0 04-Jan-2011 15:37:09
       0000000110d6ea10 04-Jan-2011 15:37:40
    }

获取引用该事务 ID 的数据并放入 test.old：

    # undo -o test.old -t 0x0000000110d6e9d0 test
    # cat test.old
    Hello
    world
    # cat test
    Hello
    world
    some more data

也可以指定 `d` 标志并得到 diff 输出：

    # undo -d -o test.diff -t 0x0000000110d6e9d0 test
    # cat test.diff
    --- test@@0x000000110d6e9d0   2010-01-04 15:36:31 -0600
    +++ test       2011-01-04 15:37:32 -0600
    @@ -1,2 +1,3 @@
     Hello
     world
    +some more data

## 恢复目录

要把目录恢复到先前版本，我们将使用 **cpdup** 命令与特殊 HAMMER 表示法 `@@`。

首先，需要获取目录的历史记录；为此使用 *undo* 工具。

    # undo -ai test
    test: ITERATE ENTIRE HISTORY
           0x00000001126152b0 04-Jan-2011 21:08:22
           0x0000000112615330 04-Jan-2011 21:08:42
    # ls test
    testfile1 testfile2

如你所见，我已经在 test 目录中创建了两个文件。现在恢复 test 目录的先前版本。

    # cpdup test@@0x00000001126152b0 testold
    # ls testold
    testfile1

可以使用 `@@` 表示法访问文件或目录的先前版本。例如：

    dirname/filename@@0x_64bit tid

不过，访问历史的常见方式是使用快照。

## 调整历史保留

如果不修剪或整理碎片，HAMMER 会高效地用历史填满硬盘。要清理并释放空间，有 *hammer cleanup* 命令，它会重新分块、修剪、再平衡等。DragonFly 默认每晚通过 [periodic(8)](https://leaf.dragonflybsd.org/cgi/web-man?command=periodic&section=8) 运行它。

hammer cleanup 会访问每个文件系统的配置文件，必要时创建它们。

配置文件格式（**hammer viconfig** filesystem）：

       snapshots  <period> <retention-time> [any]
       prune      <period> <max-runtime>
       rebalance  <period> <max-runtime>
       dedup      <period> <max-runtime>
       reblock    <period> <max-runtime>
       recopy     <period> <max-runtime>

默认值：

       snapshots  1d 60d
       prune      1d 5m
       rebalance  1d 5m
       dedup      1d 5m
       reblock    1d 5m
       recopy     30d 10m

如果自上次清理运行以来周期尚未过去，则不执行任何操作。

按默认配置，每天创建快照并保留 60 天；快照位于 /var/hammer/\<pfs\>/snapshots。对于其他操作（prune、rebalance、dedup、reblock、recopy），第二个参数是操作可耗用的最长时间。

例如 dedup 1d 30m 表示每天对 HAMMER 文件系统去重一次，最多 30 分钟。

重新分块会重排所有元素，从而整理文件系统碎片并释放可复用空间。每月还会执行一次 recopy。

完整细节见 HAMMER(8)。
