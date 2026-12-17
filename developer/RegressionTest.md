# 回归测试

## TET

一个自动系统，用来检查反复出现的旧缺陷或尚未满足的标准符合性。

参见 FreeBSD 的 <http://wikitest.freebsd.org/TetIntegration>，了解结构化方法的思路。

## 轻量级测试用例框架

在 2009 年 Google Summer of Code 期间，我编写了一个轻量级测试用例框架以及约 300 个测试用例。存储库在这里：

http://gitweb.dragonflybsd.org/~beket/pcca-tests.git

如果有人想快速试用：

    $ git clone git://gitweb.dragonflybsd.org/~beket/pcca-tests.git
    $ cd pcca-tests
    $ cat README | less      # 并确保满足宿主 OS 的要求
    $ ./mktests.sh -sbr

请告诉我你遇到的任何问题。
