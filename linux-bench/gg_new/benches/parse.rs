use gungraun::prelude::*;
use pest::Parser;
use pest_grammars::{http, json, toml};
use std::hint::black_box;

#[library_benchmark]
#[bench::data_json(include_str!("../../../grammars/benches/data.json"))]
#[bench::main_i18n_json(include_str!("../../../grammars/benches/main.i18n.json"))]
#[bench::wpt_setters_json(include_str!("../../../in/wpt_setters.json"))]
fn json_parse(s: &str) -> usize {
    json::JsonParser::parse(json::Rule::json, black_box(s)).unwrap().flatten().count()
}

#[library_benchmark]
#[bench::examples_toml(include_str!("../../../grammars/tests/examples.toml"))]
fn toml_parse(s: &str) -> usize {
    toml::TomlParser::parse(toml::Rule::toml, black_box(s)).unwrap().flatten().count()
}

#[library_benchmark]
#[bench::requests_http(include_str!("../../../grammars/benches/requests.http"))]
fn http_parse(s: &str) -> usize {
    http::HttpParser::parse(http::Rule::http, black_box(s)).unwrap().flatten().count()
}

// This input has a syntax error at line 7247, so this measures the error path.
#[library_benchmark]
#[bench::tomlfuzzsample1_error(include_str!("../../../grammars/resources/test/tomlfuzzsample1.toml"))]
fn toml_parse_error(s: &str) -> String {
    toml::TomlParser::parse(toml::Rule::toml, black_box(s)).unwrap_err().to_string()
}

library_benchmark_group!(name = parse, benchmarks = [json_parse, toml_parse, http_parse, toml_parse_error]);
main!(library_benchmark_groups = parse);
