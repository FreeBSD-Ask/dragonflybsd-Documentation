# 如何安装 KVM 客户机

以下是在 KVM 宿主机上安装 DragonFly BSD 客户机的方法：

1.  在 Linux 宿主机上安装 kvm-84 或更高版本
2.  下载 DragonFly BSD ISO，例如 dfly-2.2.1_REL.iso
3.  创建客户机，配置 cpu(2)、内存（1024m+）、磁盘（ide）、cdrom（ide）、网卡（e1000）
4.  使用 DragonFly BSD ISO 以 `-no-kvm` 选项启动客户机，否则屏幕会***一团糟***！
5.  照常安装 DragonFly BSD
6.  设置网络与 sshd，确保能登录客户机
7.  关闭 DragonFly BSD 客户机
8.  照常重启 DragonFly BSD 客户机（不带 `-no-kvm` 选项）
9.  通过 ssh 登录 DragonFly BSD 客户机

客户机中可能遇到时钟同步/抖动问题——如果是这样，以下内容可能有帮助：

http://lists.dragonflybsd.org/pipermail/users/2013-October/090184.html

有几种 cputimer。可以通过可调参数（/boot/loader.conf）禁用它们：`hw.tsc_cputimer_enable="0"`（禁用 TSC cputimer，默认启用）；`debug.acpi.disabled="hpet timer"`（禁用 HPET 与 ACPI cputimer，默认启用）。

如果它们全部启用（默认）且全部正常，优先级关系是 TSC \> HPET \> ACPI。

如果它们全部禁用，剩下的只有 i8254。
