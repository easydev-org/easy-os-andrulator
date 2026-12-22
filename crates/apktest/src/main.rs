use andrulator_apk::{parse_arsc, parse_axml, Apk, AxmlValue};

fn main() {
    let path = std::env::args().nth(1).expect("apk path");
    let data = std::fs::read(&path).expect("read apk");
    let apk = Apk::parse(data).expect("parse apk");
    println!("entries: {:?}", apk.entries.iter().map(|e| e.name.clone()).collect::<Vec<_>>());
    let manifest = apk.read("AndroidManifest.xml").expect("manifest");
    let root = parse_axml(&manifest).expect("axml");
    println!("manifest root={} package={:?}", root.name, root.attr("package").map(|a| format!("{:?}", a.value)));
    for act in root.children_named("application").flat_map(|a| a.children_named("activity")) {
        let name = act.attr("name").map(|a| match &a.value { AxmlValue::String(s) => s.clone(), v => format!("{:?}", v) });
        println!("activity {:?}", name);
    }
    let arsc = apk.read("resources.arsc").expect("arsc");
    let rt = parse_arsc(&arsc).expect("arsc parse");
    println!("arsc strings={} packages={}", rt.strings.len(), rt.packages.len());
    for p in &rt.packages {
        println!("pkg {} id={:#x} types={:?} keys={:?} entries={}", p.name, p.id, p.type_names, p.key_names, p.entries.len());
        for (id, v) in &p.entries {
            let s = rt.get_string(*id);
            println!("  {:#010x} type={} data={} string={:?}", id, v.res_type, v.data, s);
        }
    }
}
