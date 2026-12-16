# Simon Schubert 待办

## 杂项

- 导入 GDB 6.8

## HAMMER

- 把快照条目作为 btree 节点维护，而不是软链接

- 更好的磁盘布局以减少寻道时间

- “免费副本”——缓存最近读写的块 CRC，写入时检查 CRC，匹配时验证块相同，然后只需创建指向原始数据的 btree 链接。这也可以在 hammer cleanup 过程中完成，实际上对文件系统去重。

## 内存管理（内核）

总体目标：减少 malloc() 的使用，改用对象缓存分配。这应能提高性能。

- 使 free() 非阻塞。目前调用 free() 可能阻塞，因为它可能需要获取 BGL，也许还需要等待其他锁（需要检查）。

  这使我们能够以符合 DragonFly 语义的方式使用 free()，即可以在临界区、持有自旋锁时或在中断中使用。

  为此，需要：

- 把锁定推入 vm_map\_\* 例程

- 确保 free() 的任何代码路径都不会阻塞

- 完善 objcache，使其像 Bonwick 描述的那样工作，最重要的是：让 magazines 根据 depot 锁争用调整大小

- 实现真正的 slab 分配器（Bonwick），并让 objcache 改用它。可以使用按 CPU（我认为不太好）或按 NUMA 集群的 slab，但开始时肯定可以对所有分配使用一个 slab，因为大多数分配应由 objcache 满足（而且已经由 depot 锁串行化）

- 查找并修改那些假定 2 的幂大小请求必然按 2 的幂对齐分配的代码路径

- 让 malloc() 与 free() 对合理大小的分配使用 objcache，对更大的分配使用 kmem

## 启动

调查系统为何不能在一秒内启动。我有一台快机器，这应该可行。某处有延迟在累积。也许使用内核线程进行探测/初始化。

## 性能分析

移植 [pmc](http://people.freebsd.org/~jkoshy/projects/perf-measurement/)（也许还有类似 oprofile 的东西），以便找到问题区域。
