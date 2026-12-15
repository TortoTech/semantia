//! Only public, embedded examples are eligible for publication.
use semantia::{
    Block, CaptionClassifier, CaptionInput, HeadingClassifier,
    classifier::{self, caption, heading},
    eval::{Case, SampleInput, validate},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::error::Error;

fn task<I, P, S>(
    examples: &str,
    graph: Value,
    trace: impl Fn(&I) -> (P, &'static [&'static str], Vec<S>),
) -> Result<Value, Box<dyn Error>>
where
    I: SampleInput + DeserializeOwned + Serialize,
    P: DeserializeOwned + Serialize,
    S: Serialize,
{
    let cases: Vec<Case<I, P>> = serde_json::from_str(examples)?;
    validate(&cases)?;
    let rows:Vec<_>=cases.iter().map(|case|{
        let (actual,rules,trace)=trace(&case.input);
        json!({"id":case.id,"input":case.input,"expected":case.expected,"actual":actual,"rules":rules,"trace":trace})
    }).collect();
    Ok(json!({"graph":graph,"cases":rows}))
}

fn main() -> Result<(), Box<dyn Error>> {
    let headings = task(
        include_str!("../fixtures/headings.json"),
        json!({"entry":heading::ENTRY,"nodes":heading::NODES,"limits":heading::LIMITS}),
        |b: &Block| {
            let (d, s) = HeadingClassifier.trace(b);
            (d.role, d.rules, s)
        },
    )?;
    let captions = task(
        include_str!("../fixtures/captions.json"),
        json!({"entry":caption::ENTRY,"nodes":caption::NODES,"limits":caption::LIMITS}),
        |b: &CaptionInput| {
            let (d, s) = CaptionClassifier.trace(b);
            (d.role, d.rules, s)
        },
    )?;
    macro_rules! passage {
        ($name:literal, $module:ident, $classifier:ident) => {{
            let nodes=classifier::$module::NODES;
            task(include_str!(concat!("../fixtures/", $name, ".json")),
                json!({"entry":nodes[0].id,"nodes":nodes,"limits":{}}),
                |b: &semantia::Passage| {
                    let (d,s)=semantia::$classifier.trace(b);
                    (d.role,d.rules,s)
                })?
        }};
    }
    let report = json!({
        "version":env!("CARGO_PKG_VERSION"),
        "commit":std::env::var("GITHUB_SHA").ok(),
        "tasks":{
            "headings":headings,"captions":captions,
            "attributions":passage!("attributions",attribution,AttributionClassifier),
            "lists":passage!("lists",list,ListClassifier),
            "quotes":passage!("quotes",quote,QuoteClassifier),
            "ordinals":passage!("ordinals",ordinal,HeadingOrdinalClassifier),
            "separators":passage!("separators",separator,SeparatorClassifier),
            "definitions":passage!("definitions",definition,DefinitionClassifier),
            "footnotes":passage!("footnotes",footnote,FootnoteClassifier),
        },
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
