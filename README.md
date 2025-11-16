# 菜单键转播放键

机械革命笔记本上的`Copilot`键在控制台可以关闭，关闭后会变成`Menu`键  
通过捕捉`Menu`键并映射为`播放/暂停`键，充分利用键盘按键  

## 使用方法

在[Releases](https://github.com/xiaotian2333/menu-to-playpause/releases)下载exe程序  
右键使用管理员运行即可  

> 如果未以管理员身份运行，会导致某些以管理员权限的程序或在全屏模式下无法正常响应按键  

## 开机自启

如需要配置开机自启，可在任务计划程序中自行配置，需勾选使用最高权限运行

## 编译

确保你已安装`rust`环境

```bash
cargo build --release
```
