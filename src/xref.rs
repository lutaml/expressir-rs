//! The eengine `--xref` cross-reference report (eengine parity).
//!
//! The emission grammar is `exp-engine-engine/plugins/xref/write-object.lisp`
//! (the CLI in eengine 5.0.20-Beta1 mis-routes `-schema` at the top
//! level, so the source writer is the operative spec):
//!
//! ```text
//! /* Schemata: N1,N2 */
//!
//! /* ================================================== */
//! -- Name: 'section'
//!
//! --------------------------------------------------
//! #42=ENTITY_NAME
//!     OWNER.attr1: 'value'
//!     OWNER.attr2: #1<ENT>,#2<ENT>
//!   refs: #51<OTHER> or <<None>>
//! ```
//!
//! Semantics carried over from the Lisp runtime:
//! - `file-attribs` = the entity's explicit attributes including
//!   inherited ones, supertype chain first.
//! - `used-in` is maintained with `pushnew` (each referencing
//!   instance appears once per target) and `push` prepends, so the
//!   refs list is in reverse instance-discovery order.
//! - Names render uppercase (the eek tokenizer upcases tokens);
//!   attribute names render lowercase; complex instances render
//!   `#id=(A+B)` with the parts sorted by `string<`; the partial
//!   sub-headers are capitalized (`CAT_A` → `Cat_a`).

use std::collections::HashMap;

use serde_json::Value;

use crate::population::{parse_full_population, Instance, P21Value, Record};
use crate::ParsedTree;

const RULE: &str = "/* ================================================== */";
const SEP: &str = "--------------------------------------------------";

/// One schema entity: display name plus the wire's supertype refs and
/// explicit attribute names.
struct EntityInfo {
    name: String,
    supers: Vec<String>,
    explicit: Vec<String>,
}

/// The parsed schema side: the schema names (the Schemata line) and
/// the per-entity table.
struct SchemaTable {
    schemata: Vec<String>,
    entities: HashMap<String, EntityInfo>,
}

/// Parses the EXPRESS schema side into the entity table the report
/// needs: per entity, the explicit attributes (inherited chains are
/// walked on demand) and the supertype references.
fn schema_table(schema_source: &str) -> Result<SchemaTable, String> {
    let tree = ParsedTree::parse(schema_source).map_err(|e| format!("schema parse: {e:?}"))?;
    let wire = tree
        .to_model_json("schema.exp")
        .map_err(|e| format!("schema wire: {e:?}"))?;
    let mut schemata = Vec::new();
    let mut entities = HashMap::new();
    for schema in wire
        .get("schemas")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(name) = schema.get("id").and_then(Value::as_str) {
            schemata.push(name.to_uppercase());
        }
        for entity in schema
            .get("entities")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(name) = entity.get("id").and_then(Value::as_str) else {
                continue;
            };
            let supers = entity
                .get("subtype_of")
                .and_then(Value::as_array)
                .map(|refs| {
                    refs.iter()
                        .filter_map(|r| r.get("id").and_then(Value::as_str))
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let explicit = entity
                .get("attributes")
                .and_then(Value::as_array)
                .map(|attrs| {
                    attrs
                        .iter()
                        .filter(|a| a.get("kind").and_then(Value::as_str) == Some("EXPLICIT"))
                        .filter_map(|a| a.get("id").and_then(Value::as_str))
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            entities.insert(
                name.to_lowercase(),
                EntityInfo {
                    name: name.to_uppercase(),
                    supers,
                    explicit,
                },
            );
        }
    }
    Ok(SchemaTable { schemata, entities })
}

/// The entity's file attributes: the explicit attributes including
/// inherited ones, supertype chain first, as (owner-name, attr-name)
/// pairs. Cycle-safe; computed per entity with memoization.
fn file_attribs(
    lower: &str,
    entities: &HashMap<String, EntityInfo>,
    memo: &mut HashMap<String, Vec<(String, String)>>,
) -> Vec<(String, String)> {
    let Some(info) = entities.get(lower) else {
        return Vec::new();
    };
    if let Some(cached) = memo.get(lower) {
        return cached.clone();
    }
    // Mark visited before walking supers so inheritance cycles stop.
    memo.insert(lower.to_string(), Vec::new());
    let mut chain: Vec<(String, String)> = Vec::new();
    for sup in &info.supers {
        chain.extend(file_attribs(&sup.to_lowercase(), entities, memo));
    }
    for attr in &info.explicit {
        chain.push((info.name.clone(), attr.clone()));
    }
    memo.insert(lower.to_string(), chain.clone());
    chain
}

/// A population instance as the report sees it: display name in the
/// id line / refs entries, the per-partial records for complex
/// instances, and the parameter records for attribute pairing.
struct InstInfo {
    /// The id-line keyword: `ENTITY` or the complex `A+B` (sorted).
    display: String,
    simple: Option<Record>,
    complex: Option<Vec<Record>>,
}

impl InstInfo {
    fn keyword_of(record: &Record) -> String {
        record.keyword.to_uppercase()
    }

    fn from(instance: &Instance) -> Self {
        match instance {
            Instance::Simple(record) => InstInfo {
                display: Self::keyword_of(record),
                simple: Some(record.clone()),
                complex: None,
            },
            Instance::Complex(parts) => {
                let mut names: Vec<String> = parts.iter().map(Self::keyword_of).collect();
                names.sort();
                InstInfo {
                    display: names.join("+"),
                    simple: None,
                    complex: Some(parts.clone()),
                }
            }
        }
    }

    /// The `#id<NAME>` form used inside attribute values and refs.
    fn reference_text(&self, id: u64) -> String {
        format!("#{id}<{}>", self.display)
    }
}

/// Renders a parameter value in xref encoding (`:name-only t`).
fn write_value(value: &P21Value, instances: &HashMap<u64, InstInfo>) -> String {
    match value {
        P21Value::Unset => "$".to_string(),
        P21Value::Derived => "*".to_string(),
        P21Value::Bool(true) => ".T.".to_string(),
        P21Value::Bool(false) => ".F.".to_string(),
        // The eek tokenizer upcases tokens, so enumerations render
        // uppercase (`BLUE`) regardless of the file's spelling.
        P21Value::Enum(name) => format!(".{}.", name.to_uppercase()),
        P21Value::Binary(text) | P21Value::Number(text) => text.clone(),
        // Strings keep their case; embedded apostrophes double.
        P21Value::Str(text) => format!("'{}'", text.replace('\'', "''")),
        P21Value::Ref(id) => instances
            .get(id)
            .map(|info| info.reference_text(*id))
            .unwrap_or_else(|| format!("#{id}")),
        P21Value::Constant(text) => text.clone(),
        P21Value::Typed(typed) => format!(
            "{}({})",
            typed.keyword.to_uppercase(),
            write_params(&typed.params, instances)
        ),
        P21Value::List(items) => {
            let inner: Vec<String> = items.iter().map(|v| write_value(v, instances)).collect();
            format!("({})", inner.join(","))
        }
    }
}

fn write_params(params: &[P21Value], instances: &HashMap<u64, InstInfo>) -> String {
    params
        .iter()
        .map(|v| write_value(v, instances))
        .collect::<Vec<_>>()
        .join(",")
}

/// Every `#id` reachable in a parameter list, in discovery order
/// (depth-first over lists and typed parameters).
fn collect_refs(value: &P21Value, out: &mut Vec<u64>) {
    match value {
        P21Value::Ref(id) => out.push(*id),
        P21Value::List(items) => {
            for item in items {
                collect_refs(item, out);
            }
        }
        P21Value::Typed(typed) => {
            for param in &typed.params {
                collect_refs(param, out);
            }
        }
        _ => {}
    }
}

/// The capitalized partial header form: `CAT_A` → `Cat_a`.
fn capitalize(name: &str) -> String {
    let mut chars: Vec<char> = name.to_lowercase().chars().collect();
    if let Some(first) = chars.first_mut() {
        *first = first.to_ascii_uppercase();
    }
    chars.into_iter().collect()
}

/// Emits one `  refs:` line: the `used-in` list rendered `#id<NAME>`
/// or `<<None>>`.
fn write_refs(used_in: &[u64], instances: &HashMap<u64, InstInfo>) -> String {
    if used_in.is_empty() {
        return "  refs: <<None>>".to_string();
    }
    let entries: Vec<String> = used_in
        .iter()
        .map(|id| {
            instances
                .get(id)
                .map(|info| info.reference_text(*id))
                .unwrap_or_else(|| format!("#{id}"))
        })
        .collect();
    format!("  refs: {}", entries.join(","))
}

/// Builds the report body for one data section's instances.
fn write_instances(
    ids: &[u64],
    instances: &HashMap<u64, InstInfo>,
    order: &HashMap<u64, usize>,
    entities: &HashMap<String, EntityInfo>,
    used_in: &HashMap<u64, Vec<u64>>,
    out: &mut String,
) {
    let mut memo = HashMap::new();
    for id in ids {
        let Some(info) = instances.get(id) else {
            continue;
        };
        out.push_str(SEP);
        out.push('\n');
        if let Some(records) = &info.complex {
            // The id line sorts the parts (string<); the partial
            // blocks follow in the record's own order.
            out.push_str(&format!("#{id}=({})\n", info.display));
            for record in records {
                let keyword = InstInfo::keyword_of(record);
                out.push_str(&format!("    -- {}\n", capitalize(&keyword)));
                let chain = file_attribs(&keyword.to_lowercase(), entities, &mut memo);
                let pairs = chain.iter().map(|(_, attr)| attr.as_str());
                for (attr, value) in pairs.zip(record.params.iter()) {
                    out.push_str(&format!("    {attr}: {}\n", write_value(value, instances)));
                }
            }
        } else if let Some(record) = &info.simple {
            let keyword = InstInfo::keyword_of(record);
            out.push_str(&format!("#{id}={keyword}\n"));
            let chain = file_attribs(&keyword.to_lowercase(), entities, &mut memo);
            for ((owner, attr), value) in chain.iter().zip(record.params.iter()) {
                out.push_str(&format!(
                    "    {owner}.{}: {}\n",
                    attr.to_lowercase(),
                    write_value(value, instances)
                ));
            }
        }
        let mut refs = used_in.get(id).cloned().unwrap_or_default();
        // pushnew prepends, so discovery order reverses; restore
        // source order for stability before mirroring the reverse.
        refs.sort_by_key(|rid| order.get(rid).copied().unwrap_or(usize::MAX));
        refs.reverse();
        refs.dedup();
        out.push_str(&write_refs(&refs, instances));
        out.push('\n');
    }
}

/// The full `--xref` report over an EXPRESS schema and a Part 21
/// population.
pub fn xref(schema_source: &str, population_source: &str) -> Result<String, String> {
    let table = schema_table(schema_source)?;
    let entities = &table.entities;
    let population =
        parse_full_population(population_source).map_err(|e| format!("population parse: {e}"))?;

    let mut instances: HashMap<u64, InstInfo> = HashMap::new();
    let mut order: HashMap<u64, usize> = HashMap::new();
    for (index, (id, instance)) in population.instances.iter().enumerate() {
        instances.insert(*id, InstInfo::from(instance));
        order.insert(*id, index);
    }

    // The used-in lists: pushnew per discovered reference, in source
    // order (the emitter mirrors them back out).
    let mut used_in: HashMap<u64, Vec<u64>> = HashMap::new();
    for (id, instance) in &population.instances {
        let records: &[Record] = match instance {
            Instance::Simple(record) => std::slice::from_ref(record),
            Instance::Complex(parts) => parts,
        };
        let mut found = Vec::new();
        for record in records {
            for param in &record.params {
                collect_refs(param, &mut found);
            }
        }
        for target in found {
            let entry = used_in.entry(target).or_default();
            if !entry.contains(id) {
                entry.push(*id);
            }
        }
    }

    let mut out = String::new();
    out.push_str(&format!("/* Schemata: {} */\n\n", table.schemata.join(",")));

    let sections: Vec<(Option<String>, Vec<u64>)> = if population.sections.is_empty() {
        vec![(
            None,
            population.instances.iter().map(|(id, _)| *id).collect(),
        )]
    } else {
        population
            .sections
            .iter()
            .map(|s| (s.name.clone(), s.instance_ids.clone()))
            .collect()
    };
    for (name, ids) in &sections {
        out.push_str(RULE);
        out.push('\n');
        if let Some(name) = name {
            out.push_str(&format!("-- Name: '{name}'\n"));
        }
        out.push('\n');
        write_instances(ids, &instances, &order, entities, &used_in, &mut out);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHEMA: &str = r#"
SCHEMA demo_schema;
  ENTITY base;
    id : STRING;
    name : STRING;
  END_ENTITY;
  ENTITY product
    SUBTYPE OF (base);
    description : OPTIONAL STRING;
    frame_of_reference : product_category;
  END_ENTITY;
  ENTITY deep
    SUBTYPE OF (product);
    remark : STRING;
  END_ENTITY;
  ENTITY product_category;
    name : STRING;
  END_ENTITY;
  ENTITY cat_a;
    a1 : STRING;
  END_ENTITY;
  ENTITY cat_b;
    b1 : STRING;
  END_ENTITY;
  ENTITY holder;
    which : product;
    many : LIST [1:?] OF product;
  END_ENTITY;
END_SCHEMA;
"#;

    const POPULATION: &str = r#"
ISO-10303-21;
HEADER;
FILE_NAME('demo.p21');
FILE_SCHEMA(('demo_schema'));
ENDSEC;
DATA;
#1=BASE('b1','Base');
#2=PRODUCT('p1','Widget','desc',$);
#3=DEEP('d1','Deep one','deep desc',$,'r');
#4=PRODUCT_CATEGORY('cat');
#5=(CAT_A('x')CAT_B('y'));
#6=HOLDER(#2,(#2,#3));
#7=PRODUCT('p2',#4,'d2',.blue.);
ENDSEC;
END-ISO-10303-21;
"#;

    #[test]
    fn renders_the_report_per_the_eengine_grammar() {
        let report = xref(SCHEMA, POPULATION).unwrap();
        let expected = "\
/* Schemata: DEMO_SCHEMA */

/* ================================================== */

--------------------------------------------------
#1=BASE
    BASE.id: 'b1'
    BASE.name: 'Base'
  refs: <<None>>
--------------------------------------------------
#2=PRODUCT
    BASE.id: 'p1'
    BASE.name: 'Widget'
    PRODUCT.description: 'desc'
    PRODUCT.frame_of_reference: $
  refs: #6<HOLDER>
--------------------------------------------------
#3=DEEP
    BASE.id: 'd1'
    BASE.name: 'Deep one'
    PRODUCT.description: 'deep desc'
    PRODUCT.frame_of_reference: $
    DEEP.remark: 'r'
  refs: #6<HOLDER>
--------------------------------------------------
#4=PRODUCT_CATEGORY
    PRODUCT_CATEGORY.name: 'cat'
  refs: #7<PRODUCT>
--------------------------------------------------
#5=(CAT_A+CAT_B)
    -- Cat_a
    a1: 'x'
    -- Cat_b
    b1: 'y'
  refs: <<None>>
--------------------------------------------------
#6=HOLDER
    HOLDER.which: #2<PRODUCT>
    HOLDER.many: (#2<PRODUCT>,#3<DEEP>)
  refs: <<None>>
--------------------------------------------------
#7=PRODUCT
    BASE.id: 'p2'
    BASE.name: #4<PRODUCT_CATEGORY>
    PRODUCT.description: 'd2'
    PRODUCT.frame_of_reference: .BLUE.
  refs: <<None>>
";
        assert_eq!(report, expected);
    }

    #[test]
    fn refs_are_deduped_per_referencing_instance() {
        // #2 is referenced by #6 twice (attr + list) but the used-in
        // list carries it once (the runtime's pushnew).
        let report = xref(SCHEMA, POPULATION).unwrap();
        let block = report.split("#2=PRODUCT\n").nth(1).unwrap();
        let body = block
            .split("--------------------------------------------------")
            .next()
            .unwrap();
        assert_eq!(body.matches("#6<HOLDER>").count(), 1);
        assert!(body.ends_with("  refs: #6<HOLDER>\n"));
    }

    #[test]
    fn complex_references_render_sorted_parts() {
        let schema = SCHEMA;
        let population = r#"
ISO-10303-21;
HEADER;
FILE_NAME('x');
FILE_SCHEMA(('demo_schema'));
ENDSEC;
DATA;
#1=(CAT_B('y')CAT_A('x'));
#2=HOLDER(#1,(#1));
ENDSEC;
END-ISO-10303-21;
"#;
        let report = xref(schema, population).unwrap();
        assert!(report.contains("    HOLDER.which: #1<CAT_A+CAT_B>\n"));
        assert!(report.contains("  refs: #2<HOLDER>\n"));
    }

    #[test]
    fn strings_double_embedded_apostrophes() {
        let population = r#"
ISO-10303-21;
HEADER;
FILE_NAME('x');
FILE_SCHEMA(('demo_schema'));
ENDSEC;
DATA;
#1=BASE('it''s','n');
ENDSEC;
END-ISO-10303-21;
"#;
        let report = xref(SCHEMA, population).unwrap();
        assert!(report.contains("    BASE.id: 'it''s'\n"));
    }

    #[test]
    fn named_sections_render_their_headers() {
        let population = r#"
ISO-10303-21;
HEADER;
FILE_NAME('x');
FILE_SCHEMA(('demo_schema'));
ENDSEC;
DATA('one');
#1=BASE('b','n');
ENDSEC;
END-ISO-10303-21;
"#;
        let report = xref(SCHEMA, population).unwrap();
        let expected = "\
/* Schemata: DEMO_SCHEMA */

/* ================================================== */
-- Name: 'one'

--------------------------------------------------
#1=BASE
    BASE.id: 'b'
    BASE.name: 'n'
  refs: <<None>>
";
        assert_eq!(report, expected);
    }

    #[test]
    fn typed_parameters_and_unknown_targets_render() {
        let population = r#"
ISO-10303-21;
HEADER;
FILE_NAME('x');
FILE_SCHEMA(('demo_schema'));
ENDSEC;
DATA;
#1=PRODUCT('p1',WRAPPER(#4),'d',$);
ENDSEC;
END-ISO-10303-21;
"#;
        let report = xref(SCHEMA, population).unwrap();
        assert!(report.contains("    BASE.name: WRAPPER(#4)\n"));
        // #4 does not exist; the ref stays bare.
        assert!(report.contains("  refs: <<None>>"));
    }
}
