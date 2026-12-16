# 设置 TFTP 服务器

本文介绍如何在 DragonFlyBSD 1.3.x 服务器上设置 tftp 服务器。事实证明，设置 tftp 并不像名字暗示的那样简单。在用 tftp 轻松收发文件之前，需要完成相当多任务。通常人们用 tftp 从 Cisco 路由器等网络设备收发配置文件。它也被用作远程启动计算机的方法。

## 1. 什么是 TFTP？

TFTP，即简单文件传输协议（[“RFC 1350”](http://www.faqs.org/rfcs/rfc1350.html)），是一种简单协议，用于在网络上收发文件，而不需要远程系统上的账户或密码。TFTP 使用 UDP 的 69 端口运行。如果想深入了解 TFTP 及其工作原理，请访问：

[“Trivial File Transfer Protocol”](http://en.wikipedia.org/wiki/TFTP)（http://en.wikipedia.org/wiki/TFTP）

**注意：** 由于缺乏认证，DragonFlyBSD 上的 TFTP 服务器只允许读写公开可读的文件。

## 2. 设置 TFTP 服务器

DragonFlyBSD 默认已安装 TFTP 服务器。默认 tftp 服务器非常适合大多数文件传输任务，例如向 Cisco 路由器发送配置或从其接收配置。要使用默认 TFTP 服务器，需要执行几个步骤。

### 2.1 编辑 inetd.conf(8) 文件

启动 TFTP 服务器首先要编辑 /etc/inetd.conf(8) 文件。Inetd 被称为“超级服务器”。它最早出现在 4.3BSD 中，通过监听特定 UDP 或 TCP 端口，把连接传给相应网络服务来管理网络服务。

用你喜欢的编辑器打开 /etc/inetd.conf(8) 文件，取消以下行的注释，并在 -s 前添加 -l（字母 `el`）：

    #tftp   dgram   udp     wait    root    /usr/libexec/tftpd      tftpd -s /tftpboot

使其看起来像：

    tftp   dgram   udp     wait    root    /usr/libexec/tftpd      tftpd -l -s /tftpboot

**注意**：添加 l 会启用日志记录，使用 tftp 时最好有日志。这实际上是可选的。如果不关心连接与传输日志，就不要使用 -l 标志。稍后详述。

你应该已经注意到 tftp 行提到了 /tftpboot 目录。该目录默认不存在，因此需要创建它。因此需要进入下一步。

### 2.2 创建 /tftpboot 目录

inetd.conf(8) 文件中的 ***tftp*** 行用 -s 标志指定要切换到的目录。该目录是放置文件的位置。TFTPD 服务器不会查看其他任何目录，因此需要执行以下命令创建该目录：

    # mkdir /tftpboot

**注意：**

**你想 GET/PUT 的任何文件都必须已位于 /tftpboot 目录中，并且必须全局可读/可写。TFTPD 手册页中说明了这一点，但需要进一步强调。**

例如，如果要 GET/PUT 文件 ***router-config***，请确保 ***/tftpboot/router-config*** 存在且权限设为 666。例如：

    # touch /tftpboot/router-config

现在文件已创建。

    # chmod 666 /tftpboot/router-config

现在文件全局可读。怎么知道？看看……

    # ls -l /tftpboot/

    total 0

    -rw-rw-rw-  1 root  wheel  0 Oct 14 16:53 router-config

### 2.3 编辑 syslog.conf(5) 文件

我前面提到，为 tftpd(8) 服务使用 -l 标志以记录连接与传输是个好主意。TFTPD 使用 LOG_FTP 设施记录日志。需要让 syslog 监听该设施，并把日志信息输出到文件。如果你像我一样认为记录 tftp(1) 连接与传输是好事，请遵循以下步骤。

用你喜欢的编辑器打开 /etc/syslog.conf(5) 文件，并添加以下行：

    ftp.*                                           /var/log/ftplog

**注意**：我把该行放在以“cron”开头的行之后。

现在已配置 syslogd(8) 服务器监听 LOG_FTP 设施，接下来需要 a) 在 /var/log 中创建名为 ftplog 的日志文件；b) 重启 syslogd(8) 服务器。

#### 2.3.1 创建 ftp 日志文件

要创建前面提到的 ftp 日志文件，请执行：

    # touch /var/log/ftplog

**注意**：这会在 ***/var/log*** 目录中创建名为 **ftplog** 的零长度文件，使用默认 root 权限（你正在使用 root 吧？）。syslogd(8) 将把 LOG_FTP 日志放入这里。

#### 2.3.2 重启 syslogd(8) 服务器

日志文件已创建，现在需要重启 syslogd(8) 服务器，使其开始监听 LOG_FTP 数据并写入日志文件。为此执行：

    # kill -HUP `ps ax | grep syslogd | grep -v grep | awk '{print $1}'`

注意：-HUP 是挂断信号，本质上使进程重启，从而重新读取自己的配置文件。

此时 syslogd(8) 已重启，应正在监听 LOG_FTP 日志信息并输出到 /var/log/ftplog。

### 2.4 启用 inetd(8) 服务

现在已配置 /etc/inetd.conf(8) 文件，使 inetd 能监听 tftp 连接，还需要让 inetd 运行并执行监听。

你的系统可能已配置为在系统启动时自动启动 inetd(8)。如果系统未配置为启动时运行 inetd(8)（可以通过查看 inetd 进程是否运行来验证），请用你喜欢的编辑器打开 /etc/rc.conf(8) 文件并添加以下行：

    inetd_enable="YES"

注意：这会使 inetd 在系统启动时自动运行。

如果检查过 inetd(8) 进程且它确实正在运行，则需要让 inetd(8) 重新读取自己的配置文件，执行：

    # pkill -HUP inetd

注意：-HUP 是挂断信号，本质上使进程重启，从而重新读取自己的配置文件。

## 3. 测试连接

此时我们已编辑 inetd.conf(8) 文件，使其能监听传入的 tftp(1) 连接，并使用 LOG_FTP 设施记录连接。我们已创建适当的 TFTP 目录，并且希望你已在该目录中创建所需文件并使其全局可读/可写。我们还编辑了 syslog.conf(5) 文件，使其监听 LOG_FTP 信息并把数据发送到 ***/var/log*** 目录中的 **ftplog** 文件。我们还启用了 inetd(8) 服务器或重启了它，使其能重新读取配置文件。

现在该测试连接了，但首先我想再次确认 inetd(8) 正在监听 tftp 连接。我们通过查看当前打开的端口来做到这一点。执行以下命令：

    # netstat -an

应看到类似以下的行：

    udp4       0      0 *.69                  *.*

如果没看到这样的行，说明出了问题。回去查找出错的地方。

接下来尝试连接并实际 put 或 get 文件。为此执行：

    # tftp <ip address>

    tftp> put router-config

    Sent 6 bytes in 0.0 seconds

    tftp>

如果此时没有挂起并显示 “Sent”，就完成了。

## 4. 完成

恭喜！现在你有了可工作的 TFTP 服务器，可以继续把路由器配置文件（或别的什么）复制到 DragonFlyBSD 服务器上妥善保存。
