use gpui::{Hsla, hsla};

/// Returns a characteristic color for a given file icon type key.
///
/// This gives the file tree visual variety similar to JetBrains IDEs, where
/// each file type has its well-known color (TypeScript blue, Rust orange, etc.).
/// Returns `None` for types with no strong color identity, which callers should
/// treat as a fallback to `Color::Muted`.
pub fn file_type_icon_color(icon_type: &str) -> Option<Hsla> {
    match icon_type {
        // Web languages
        "typescript" => Some(hsla(0.608, 0.60, 0.55, 1.0)),
        "javascript" | "stylelint" => Some(hsla(0.148, 0.90, 0.50, 1.0)),
        "react" => Some(hsla(0.528, 0.80, 0.62, 1.0)),
        "vue" => Some(hsla(0.436, 0.60, 0.50, 1.0)),
        "svelte" | "html" | "template" => Some(hsla(0.058, 0.72, 0.55, 1.0)),
        "css" => Some(hsla(0.583, 0.55, 0.55, 1.0)),
        "sass" => Some(hsla(0.916, 0.52, 0.60, 1.0)),
        "graphql" => Some(hsla(0.886, 0.60, 0.55, 1.0)),
        "astro" => Some(hsla(0.858, 0.55, 0.58, 1.0)),

        // Systems languages
        "rust" => Some(hsla(0.053, 0.68, 0.55, 1.0)),
        "c" => Some(hsla(0.606, 0.52, 0.55, 1.0)),
        "cpp" => Some(hsla(0.666, 0.50, 0.55, 1.0)),
        "zig" => Some(hsla(0.113, 0.78, 0.56, 1.0)),
        "wgsl" | "metal" => Some(hsla(0.278, 0.45, 0.52, 1.0)),

        // JVM languages
        "java" => Some(hsla(0.090, 0.65, 0.50, 1.0)),
        "kotlin" => Some(hsla(0.722, 0.58, 0.60, 1.0)),
        "scala" => Some(hsla(0.978, 0.62, 0.55, 1.0)),
        "gradle" => Some(hsla(0.236, 0.55, 0.48, 1.0)),

        // .NET
        "csharp" => Some(hsla(0.778, 0.50, 0.58, 1.0)),

        // Scripting languages
        "python" => Some(hsla(0.584, 0.50, 0.55, 1.0)),
        "ruby" => Some(hsla(0.003, 0.68, 0.55, 1.0)),
        "lua" | "luau" => Some(hsla(0.583, 0.38, 0.55, 1.0)),
        "r" => Some(hsla(0.572, 0.62, 0.55, 1.0)),
        "julia" => Some(hsla(0.832, 0.58, 0.58, 1.0)),
        "coffeescript" => Some(hsla(0.086, 0.55, 0.45, 1.0)),

        // Functional languages
        "haskell" => Some(hsla(0.736, 0.40, 0.58, 1.0)),
        "ocaml" => Some(hsla(0.086, 0.62, 0.52, 1.0)),
        "elm" => Some(hsla(0.548, 0.60, 0.55, 1.0)),
        "elixir" | "phoenix" => Some(hsla(0.778, 0.48, 0.55, 1.0)),
        "erlang" => Some(hsla(0.003, 0.55, 0.52, 1.0)),
        "gleam" => Some(hsla(0.058, 0.72, 0.62, 1.0)),
        "fsharp" => Some(hsla(0.778, 0.50, 0.58, 1.0)),

        // Other languages
        "go" => Some(hsla(0.528, 0.72, 0.58, 1.0)),
        "swift" => Some(hsla(0.058, 0.78, 0.58, 1.0)),
        "php" => Some(hsla(0.652, 0.40, 0.58, 1.0)),
        "dart" => Some(hsla(0.567, 0.62, 0.55, 1.0)),
        "nim" => Some(hsla(0.118, 0.78, 0.56, 1.0)),
        "nix" => Some(hsla(0.557, 0.68, 0.60, 1.0)),
        "odin" => Some(hsla(0.583, 0.55, 0.55, 1.0)),
        "crystal" => Some(hsla(0.0, 0.0, 0.60, 1.0)),
        "roc" => Some(hsla(0.819, 0.68, 0.62, 1.0)),
        "v" => Some(hsla(0.397, 0.55, 0.50, 1.0)),
        "vyper" | "solidity" => Some(hsla(0.583, 0.45, 0.55, 1.0)),
        "cairo" => Some(hsla(0.083, 0.55, 0.52, 1.0)),

        // Config / data formats
        "json" | "code" => Some(hsla(0.152, 0.78, 0.52, 1.0)),
        "yaml" => Some(hsla(0.003, 0.62, 0.56, 1.0)),
        "toml" => Some(hsla(0.075, 0.60, 0.52, 1.0)),
        "kdl" => Some(hsla(0.486, 0.50, 0.52, 1.0)),
        "cue" => Some(hsla(0.583, 0.55, 0.55, 1.0)),

        // Markup / docs
        "markdown" | "document" => Some(hsla(0.612, 0.40, 0.58, 1.0)),
        "ipynb" => Some(hsla(0.086, 0.72, 0.52, 1.0)),

        // Infrastructure / DevOps
        "docker" => Some(hsla(0.572, 0.72, 0.55, 1.0)),
        "terraform" | "hcl" | "helm" => Some(hsla(0.778, 0.52, 0.55, 1.0)),
        "puppet" => Some(hsla(0.986, 0.55, 0.52, 1.0)),

        // Media
        "image" => Some(hsla(0.388, 0.50, 0.55, 1.0)),
        "audio" => Some(hsla(0.340, 0.50, 0.55, 1.0)),
        "video" => Some(hsla(0.278, 0.50, 0.55, 1.0)),
        "font" => Some(hsla(0.583, 0.38, 0.55, 1.0)),

        // Tooling / misc
        "vcs" => Some(hsla(0.058, 0.62, 0.50, 1.0)),
        "lock" => Some(hsla(0.148, 0.58, 0.56, 1.0)),
        "terminal" => Some(hsla(0.340, 0.42, 0.50, 1.0)),
        "storage" => Some(hsla(0.548, 0.48, 0.50, 1.0)),
        "diff" => Some(hsla(0.083, 0.55, 0.55, 1.0)),
        "prisma" => Some(hsla(0.548, 0.60, 0.45, 1.0)),
        "surrealql" => Some(hsla(0.583, 0.60, 0.50, 1.0)),
        "tcl" => Some(hsla(0.583, 0.42, 0.52, 1.0)),

        // Falls back to Color::Muted for default, config tooling, and project files
        _ => None,
    }
}
