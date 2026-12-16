# 如何同时使用 pf 处理 IPv6 与 IPv4

我有一个运行服务的小型 LAN、一个 IPv6 隧道与一部 VoIP 电话。它的路由器是运行 DD-WRT 的 Linksys，但路由器不再显示端口转发列表，最终甚至无法在命令行下更改转发端口。我决定用一台名为 “zyxomma”（蜻蜓的最后一个词）的 DragonFly 机器配合 pf 来替换它。

我希望做到的是：

- 有几个端口被转发到防火墙后某台机器的同一端口。我希望这些端口也能通过 IPv6 访问。
- 有些端口被重定向到 LAN 上的不同端口。它们应能通过 IPv6 在内部端口访问。
- IPv6 上的所有其他端口应被阻止。IPv4 上也应阻止，以防 zyxomma 上运行的某些恶意软件打开端口，但我没能让那生效。
- 无论 DHCP 给我什么 IP 地址，隧道都应建立。
- 电话应获得其分配带宽的更高优先级，以免通话掉线。次高优先级是 DNS。
- 我有台机器监视 SSH 连接，并阻止来自密码猜测过多 IP 地址的所有访问。来自这些 IP 地址对我所有机器的访问都应被阻止。这尚未设置，但表已经在那里。

## rc.conf

    gif_interfaces="gif0"
    ifconfig_em0="DHCP"
    ifconfig_em1="inet 192.168.7.2 netmask 255.255.255.0"
    ifconfig_em1_alias0="inet6 2001:470:deaf:beef::2 prefixlen 64"
    #gifconfig_gif0="69.132.98.107 216.66.22.2"
    gifconfig_gif0="75.176.126.216 216.66.22.2"
    ifconfig_gif0="inet6 2001:470:dead:beef::2 2001:470:dead:beef::1 prefixlen 128"
    #defaultrouter="192.168.7.1"
    ipv6_enable=YES
    ipv6_network_interfaces="gif0 em1"
    ipv6_gateway_enable=YES
    ipv6_defaultrouter="2001:470:dead:beef::1"
    rtadvd_enable=YES
    rtadvd_interfaces="em1"
    pf=YES  # rcrun enable pf
    isc_dhcpd=YES   # rcrun enable isc_dhcpd

隧道设置应通过 rc.d 脚本完成，因为在 dhcpcd 获得 IP 地址之前地址未知。我已经编写了它，在启动后运行时有效，但还没在启动时运行过。它不删除隧道设备，因为这样做会导致机器崩溃（http://bugs.dragonflybsd.org/issues/2425）。

## pf.conf

    ext_if="em0"
    ext_if6="gif0"
    int_if="em1"
    int_if6="em1"
    fwd_darner="{ 14159, 9030 }"
    fwd_chausie="{ ftp, http, smtp, ssh }"
    fwd_leopard="{ rsync, ntp, 8333 }"
    forwarded_ports="{ 110, 2222 }"
    allow_all6="{ http ssh }"
    darner="192.168.7.5"
    darner6="2001:470:deaf:beef:d5aa:96ff:fede:aaeb"
    chausie="192.168.7.4"
    chausie6="2001:470:deaf:beef:bead:edff:feca:5c05"
    leopard="192.168.7.10"
    leopard6="2001:470:deaf:beef:2a3:a0ff:fefd:5c5f"
    sipura="192.168.7.99"

    table <bruteforce> persist

    scrub in

    #电话通话每向 10 kB/s
    #出站带宽为 123 kB/s
    altq on $int_if cbq bandwidth 984Kb queue { voip,dnsq,rest }
    queue voip bandwidth 84Kb priority 3
    queue dnsq bandwidth 32Kb priority 2
    queue rest bandwidth 868Kb cbq(default,borrow)

    nat on $ext_if inet from !($ext_if) -> ($ext_if:0)

    rdr inet proto {tcp udp} from !($ext_if) to ($ext_if) port $fwd_darner -> $darner
    rdr inet proto {tcp udp} from !($ext_if) to ($ext_if) port $fwd_chausie -> $chausie
    rdr inet proto {tcp udp} from !($ext_if) to ($ext_if) port $fwd_leopard -> $leopard
    rdr on $ext_if inet proto {tcp udp} from !($ext_if) to ($ext_if) port 110 -> $darner port 6561
    rdr on $ext_if inet proto {tcp udp} from !($ext_if) to ($ext_if) port 2222 -> $darner port ssh
    nat on $int_if inet proto {tcp udp} from $int_if:network to $darner port $fwd_darner -> $int_if
    nat on $int_if inet proto {tcp udp} from $int_if:network to $chausie port $fwd_chausie -> $int_if
    nat on $int_if inet proto {tcp udp} from $int_if:network to $leopard port $fwd_leopard -> $int_if
    block quick from <bruteforce>

    block in on $ext_if6
    pass out on $ext_if6 keep state
    #block in on $ext_if
    #pass out on $ext_if keep state

    pass quick on { lo $int_if  $int_if6 } keep state
    antispoof for { lo $int_if $int_if6 $ext_if $ext_if6 }

    pass in on $ext_if6 inet6 proto {tcp udp} to $darner6 port $fwd_darner keep state
    pass in on $ext_if6 inet6 proto {tcp udp} to $chausie6 port $fwd_chausie keep state
    pass in on $ext_if6 inet6 proto {tcp udp} to $leopard6 port $fwd_leopard keep state
    pass in on $ext_if6 inet6 proto {tcp udp} to any port $allow_all6 keep state
    pass in on $ext_if inet proto {tcp udp} to any port $fwd_darner keep state
    pass in on $ext_if inet proto {tcp udp} to any port $fwd_chausie keep state
    pass in on $ext_if inet proto {tcp udp} to any port $fwd_leopard keep state
    pass in on $ext_if inet proto {tcp udp} to any port $forwarded_ports keep state
    pass in on $int_if from $sipura to any queue voip keep state
    pass in on $int_if proto {tcp udp} from any to any port 53 queue dnsq keep state

## dhclient.conf

    # option definitions common to all supported networks...
    option domain-name "ixazon.lan";
    option domain-name-servers leopard.ixazon.lan, chausie.ixazon.lan;

    default-lease-time 600;
    max-lease-time 7200;

    subnet 192.168.7.0 netmask 255.255.255.0 {
      range 192.168.7.100 192.168.7.255;
      option routers 192.168.7.2;
    }

    host sipura {
      hardware ethernet fa:de:db:ed:fa:ce;
      fixed-address 192.168.7.99;
    }
