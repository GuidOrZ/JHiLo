# JHiLo
Japanese-High-Low is a simple, configurable CLI tool that displays japanese words alongside their furigana (readings) and binary pitch-accent patterns, with various customization options.

![image](./images/demo.png)

## Work In Progress (WIP).
Jhilo is still under development.

## Installation
### From Source
Requires **Rust** and **Cargo**

```sh
git clone https://github.com/GuidOrZ/JHiLo
cd JHiLo
cargo install --path .
```

## Requirments
You need both:
- A japanese font installed on your machine.
- A dictionary file containing pitch-accent data in a supported format.
### Where to get a compatible accent dictionary
#### Kanjium
You can use the accents.txt file provided by [Kanjium](https://github.com/mifunetoshiro/kanjium/blob/master/data/source_files/raw/accents.txt)

## Configuration
JHiLo supports user configuration through a toml file.

User configuration is located at:

|Platform|Location|
|:-|:-:|
|On Linux:|~/.config/jhilo/config.toml|
|On macOs:|~/Library/Application Support/jhilo/config.toml|
|On Windows:|%APPDATA%\jhilo\config.toml|

### Example configuration
```toml
[dictionary]
source = "~/.config/jhilo/accents.txt"

[display]
centered = true
elements = ["word", "graph", "line", "pattern"]

[graph]
low = "blue"
high = 230
to_low = [200, 123, 234]
to_high = "yellow"
```

### Dictionary
The dictionary section defines the path of the accent dictionary used by JHiLo.

```toml
[dictionary]
source = "<PATH>"
```

### Display
The display section defines the layout and appearance of the output.

```toml
[display]
centered = true
elements = ["word", "reading", "space", "graph", "line", "pattern"]
```

#### Elements
The elements array defines which elements are displayed and in what order.

Elements are rendered from top to bottom, following the order specified in the array.

You can also use visual elements such as `line` and `space` to improve the layout.

The centered option controls whether the output is centered in the terminal.

`elements = ["word", "graph", "line", "pattern"]`
### Graph
The graph section allows you to customize the colors used in the pitch-accent graph.

There are four color components:

|Option|Description|
|:-|:-:|
|low|The low-pitch part of the graph|
|high|The high-pitch part of the graph|
|to_low|The transition from high to low pitch|
|to_high|The transition from low to high pitch|

Each color can be specified in one of three formats:
#### RGB
`low = [255,255,255]`

#### COLOR256
`low = 255`

#### Color name
Use a supported color name:
`low = "white"`

You can freely mix these formats across all four color components.

## Usage
Once installed you can run jhilo from your terminal.

|Command|Description|
|:-|:-:|
|jhilo|Display a random word from the dictionary|
|jhilo -s `<WORD>`|Display the searched word (if in the dictionary)|
|jhilo -r|Display a random word|
|jhilo -d `<PATH>`|Use the specified dictionary file by `<PATH>`|
