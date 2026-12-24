//! What the admin knows about a model. The scaffolder makes it from the model's source; the
//! server sends it to the screens as part of the page props.

use serde::{Deserialize, Serialize};

/// One model shown in the admin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Resource {
    /// The model type, such as `Post`.
    pub model: String,
    /// The database table, such as `posts`; also the URL segment (`/admin/posts`).
    pub table: String,
    /// Singular and plural labels for headings and buttons.
    pub label: String,
    pub plural: String,
    /// The primary key field.
    pub key: String,
    pub fields: Vec<Field>,
}

impl Resource {
    /// Fields shown as table columns: everything except long text, JSON and relations.
    pub fn columns(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| {
            !matches!(
                f.kind,
                FieldKind::Json | FieldKind::Relation { .. } | FieldKind::LongText
            )
        })
    }

    /// Fields a person can edit: not the key, timestamps the database fills, or relations.
    pub fn editable(&self) -> impl Iterator<Item = &Field> {
        self.fields.iter().filter(|f| !f.read_only)
    }

    pub fn path(&self) -> String {
        format!("/admin/{}", self.table)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    /// The Rust field name.
    pub name: String,
    /// The column, when `#[column("..")]` renames it.
    pub column: String,
    pub label: String,
    pub kind: FieldKind,
    /// `Option<..>`: may be empty.
    pub nullable: bool,
    /// `#[default]`: the database fills it when left out.
    pub has_default: bool,
    /// Shown, never edited.
    pub read_only: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FieldKind {
    Integer,
    Decimal,
    Text,
    /// A `String` named `body`, `description`, `bio`, `content` or `notes`: a textarea.
    LongText,
    Bool,
    Date,
    Timestamp,
    Uuid,
    /// A `#[belongs_to]` relation to another model.
    Relation {
        model: String,
    },
    /// Anything else (enums, JSON columns, embedded values): shown as JSON text.
    Json,
}

impl FieldKind {
    /// The `<input type>` that edits it.
    pub fn input_type(&self) -> &'static str {
        match self {
            FieldKind::Integer | FieldKind::Decimal => "number",
            FieldKind::Bool => "checkbox",
            FieldKind::Date => "date",
            FieldKind::Timestamp => "datetime-local",
            _ => "text",
        }
    }
}

/// `snake_case` or `CamelCase` to "Sentence case".
pub fn humanize(name: &str) -> String {
    let mut words = String::new();
    for (i, ch) in name.chars().enumerate() {
        if ch == '_' {
            words.push(' ');
        } else if ch.is_uppercase() && i > 0 {
            words.push(' ');
            words.extend(ch.to_lowercase());
        } else if i == 0 {
            words.extend(ch.to_uppercase());
        } else {
            words.push(ch);
        }
    }
    words.replace("  ", " ")
}

/// The table name Laravel uses for a model: snake case, plural (`BlogPost` -> `blog_posts`).
pub fn table_name(model: &str) -> String {
    let mut snake = String::new();
    for (i, ch) in model.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            snake.push('_');
        }
        snake.extend(ch.to_lowercase());
    }
    plural(&snake)
}

/// English plural, good enough for table names.
pub fn plural(word: &str) -> String {
    if let Some(stem) = word.strip_suffix('y') {
        if !stem.ends_with(['a', 'e', 'i', 'o', 'u']) {
            return format!("{stem}ies");
        }
    }
    if word.ends_with('s') || word.ends_with('x') || word.ends_with("ch") || word.ends_with("sh") {
        return format!("{word}es");
    }
    format!("{word}s")
}
