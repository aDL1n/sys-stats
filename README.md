# sys-stats
System resource monitor in the taskbar

> [!IMPORTANT]
> This app is written only for Windows

> [!WARNING]
> Windows 11 is not currently supported

![img.png](.github/assets/img.png)

## Features
- CPU usage
- GPU usage
- GPU temperature (Now supports only for nvidia)
- Free/used RAM in GB
- Free/used video memory in GB
- Free/used disk storage in GB
- Video memory usage (percent)
- Display values with title
- Display values as a graph

## Installation 
Download the latest version from the [releases](https://github.com/aDL1n/sys-stats/releases) page and just run it

## Configuration
You can add and modify the widgets and metrics that are displayed. 
Below is an example configuration

### Example
```toml
version = 1
update_interval_ms = 1000

[[widgets]]
type = "graph"
metric = "cpu.usage"
width = 40

[[widgets]]
type = "text"
title = "CPU"
metric = "cpu.usage"

[[widgets]]
type = "text"
title = "RAM"
metric = "ram.used"

[[widgets]]
type = "text"
title = "GPU"
metric = "gpu.usage"
device_index = 0

[[widgets]]
type = "text"
title = "VRAM"
metric = "vram.used"
display = "percent"

[[widgets]]
type = "vertical_bar"
metric = "vram.used"
width = 12

[[widgets]]
type = "text"
metric = "disk.used"
title = "DISK"
device_index = 0
```

### Metrics 
All available metrics
```text
cpu.usage
cpu.frequency

gpu.usage
gpu.temperature

ram.used
ram.free

vram.used
vram.free

disk.used
disk.free
```

### Widget types
All available widget types
```text
text
graph
vertical_bar
```

## TODO
- [ ] Add Windows 11 support
- [ ] Add vertical taskbar position support
- [ ] Add GUI configurator
- [x] Add disk usage monitor
- [x] Add vertical graph
- [ ] Add icon support to text and vertical graph widgets
- [ ] Add text color customization
- [ ] Add graph variations and color customization


## Contribution
I would appreciate any support for this project
