# 概述
本目录是针对 apply-patch 规范的一组端到端测试，旨在能够轻松移植到其他语言或平台。


# 规范
每个测试用例对应一个目录，由输入状态（input/）、补丁操作（patch.txt）和预期的最终状态（expected/）组成。这种结构既能让测试保持简单（即每次只测试一个补丁），又提供了足够的灵活性，可以测试跨文件的任意操作。

下面是一个简单的 apply-patch 测试用例的目录结构，它用于创建一个新文件：

```
001_add/
  input/
    foo.md
  expected/
    foo.md
    bar.md
  patch.txt
```
