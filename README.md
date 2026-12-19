# JHiLo
Japanese-High-Low is a simple, configurable CLI tool that displays Japanese words alongside their furigana (readings) and binary pitch-accent patterns, with various customization options.

![image](./images/demo.png)

> **Note:** JHiLo is still under development. Options and behavior may change!

## Installation

### From Source
Requires **Rust** and **Cargo**

```sh
git clone https://github.com/GuidOrZ/JHiLo
cd JHiLo
cargo install --path .
```

## Requirements
You need both:
- A Japanese font installed on your machine.
- A dictionary file containing pitch-accent data in a supported format.

### Where to get a compatible accent dictionary

#### Kanjium
You can use the accents.txt file provided by [Kanjium](https://github.com/mifunetoshiro/kanjium/blob/master/data/source_files/raw/accents.txt).

## Usage
Once installed you can run `jhilo` from your terminal.

|Command|Description|
|:-|:-|
|jhilo|Display a random word|
|jhilo -s `<WORD>`|Display the searched word (if it is in the dictionary)|
|jhilo -r|Display a random word|
|jhilo -d `<PATH>`|Use the specified dictionary file at `<PATH>`|

## Configuration
JHiLo is configured through a TOML file located at:

|Platform|Location|
|:-|:-|
|Linux:|~/.config/jhilo/config.toml|
|macOS:|~/Library/Application Support/jhilo/config.toml|
|Windows:|%APPDATA%\jhilo\config.toml|

### Example configuration
```toml
[dictionary]
source = "~/.config/jhilo/accents.txt"

[display]
centered = true
elements = ["word", "reading", "space", "graph", "line", "pattern"]

[graph]
bold = [true, false]
low = "blue"
high = "red"
to_high = "yellow"
to_low = "magenta"
reading = "yellow"

[headword]
bold = true
color = "white"

[reading]
bold = true
color = "white"

[pattern]
bold = true
low_color = "blue"
high_color = "red"

[line]
bold = false
color = "red"
```

### Dictionary
The `dictionary` section defines the path of the accent dictionary used by JHiLo.

```toml
[dictionary]
source = "<PATH>"
```

| Option | Description | Default |
|:-|:-|:-|
|source|Path to the accent dictionary file | None. JHiLo does not ship with a dictionary, so you must provide your own. See [Dictionary](#where-to-get-a-compatible-accent-dictionary).|

### Display
The `display` section defines the layout and appearance of the output.

```toml
[display]
centered = true
elements = ["word", "reading", "space", "graph", "line", "pattern"]
```

| Option | Description |
|:-|:-|
|centered|Whether the output is centered in the terminal|
|elements|Which elements are displayed, and in what order|

#### Elements
Elements are rendered from top to bottom, in the order given in the `elements` array.

You can also use layout elements such as `line` and `space` to improve the appearance of the output.

| Element | Description |
|:-|:-|
|word|The headword|
|reading| The reading|
|graph| The binary pitch-accent graph|
|pattern|The pitch pattern as a string of `H`s (high pitch) and `L`s (low pitch)|
|space|Vertical spacing|
|line|A separator line|

### Graph
The `graph` section customizes the appearance of the pitch-accent graph.

```toml
[graph]
bold = [true, false]
low = "blue"
high = "red"
to_high = "yellow"
to_low = "magenta"
reading = "yellow"
```

|Option|Description|
|:-|:-|
|bold|A pair of booleans. The first controls whether the graph's lines are bold, the second whether the reading shown within the graph is bold|
|low|The [color](#color) of the low-pitch part of the graph|
|high|The [color](#color) of the high-pitch part of the graph|
|to_low|The [color](#color) of the transition from high to low pitch|
|to_high|The [color](#color) of the transition from low to high pitch|
|reading|The [color](#color) of the reading shown within the graph|

### Headword
The `headword` section customizes how the Japanese headword (the `word` element) is displayed.

```toml
[headword]
bold = true
color = "white"
```

|Option|Description|
|:-|:-|
|bold|Whether the headword is displayed in bold|
|color|The [color](#color) of the headword|

### Reading
The `reading` section customizes how the reading (`reading` element) is displayed.

```toml
[reading]
bold = true
color = "white"
```

|Option|Description|
|:-|:-|
|bold|Whether the reading is displayed in bold|
|color|The [color](#color) of the reading|

### Pattern
The `pattern` section customizes how the pitch pattern (`pattern` element) is displayed as a string of `H`s and `L`s.

```toml
[pattern]
bold = true
low_color = "blue"
high_color = "red"
```

|Option|Description|
|:-|:-|
|bold|Whether the pattern is displayed in bold|
|low_color|The [color](#color) of the low-pitch (`L`) characters|
|high_color|The [color](#color) of the high-pitch (`H`) characters|

### Line
The `line` section customizes the separator line (`line` element).

```toml
[line]
bold = false
color = "red"
```

|Option|Description|
|:-|:-|
|bold|Whether the line is displayed in bold|
|color|The [color](#color) of the line|

### Color
Every option that sets a color in the configuration accepts one of three formats. You can freely mix them across options.

#### RGB
Three values from 0 to 255:

```toml
color = [255, 255, 255]
```

#### COLOR256
A single value from 0 to 255:

```toml
color = 255
```

#### Color name
One of the following names:

`black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`

```toml
color = "white"
```
