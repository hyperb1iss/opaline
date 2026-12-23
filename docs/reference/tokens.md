# Token Contract

Every builtin theme must define a minimum set of semantic tokens, styles, and gradients. This contract ensures that consuming applications can rely on these names existing in any theme.

## Required Tokens (28)

These tokens must be present in every builtin theme:

### Text (4)

```text
text.primary
text.secondary
text.muted
text.dim
```

### Background (7)

```text
bg.base
bg.panel
bg.code
bg.highlight
bg.elevated
bg.active
bg.selection
```

### Accent (4)

```text
accent.primary
accent.secondary
accent.tertiary
accent.deep
```

### Status (4)

```text
success
error
warning
info
```

### Border (2)

```text
border.focused
border.unfocused
```

### Code (7)

```text
code.keyword
code.function
code.string
code.number
code.comment
code.type
code.line_number
```

## Required Styles (14)

```text
keyword
line_number
cursor_line
selected
active_selected
focused_border
unfocused_border
success_style
error_style
warning_style
info_style
dimmed
muted
inline_code
```

## Required Gradients (5)

```text
primary
warm
success_gradient
error_gradient
aurora
```

## Name Constants

The `opaline::names` module provides compile-time constants for every required token, style, and gradient:

```rust
use opaline::names::{gradients, styles, tokens};

assert_eq!(tokens::TEXT_PRIMARY, "text.primary");
assert_eq!(styles::KEYWORD, "keyword");
assert_eq!(gradients::AURORA, "aurora");
```

Use these instead of raw strings for autocomplete support and typo prevention.

## Enforcement

Integration tests in [`tests/builtins_tests.rs`](https://github.com/hyperb1iss/opaline/blob/main/tests/builtins_tests.rs) load every builtin and check for each required token, style, and gradient. Nothing checks a theme loaded at runtime: names it leaves out fall back to neutral gray or an empty style.

## Adding Tokens to Your Theme

A custom theme that covers the full contract works in any Opaline-powered app. [Validation](../guide/custom-themes#validation) shows how to list what yours is missing. Git status colors, diff colors, and mode indicators are left to the consuming app, which can [derive them](../guide/derivation).

Use the [custom themes template](../guide/custom-themes) as a starting point.
