//! Color planning is host-independent; the native bridge is compiled only for WebAssembly.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const TAG: &str = "SolidColorPalet/";
const MAX: usize = 100;
const PALETTES: &[(&str, &[&str])] = &[
    ("cad-soft", &["#66c2a5","#fc8d62","#8da0cb","#e78ac3","#a6d854","#ffd92f","#e5c494","#b3b3b3"]),
    ("technical-muted", &["#cc6677","#332288","#ddcc77","#117733","#88ccee","#882255","#44aa99","#999933","#aa4499"]),
    ("technical-bright", &["#4477aa","#ee6677","#228833","#ccbb44","#66ccee","#aa3377","#bbbbbb"]),
    ("engineering-pastel", &["#8fafc8","#d6a28d","#9bbda2","#b2a0c8","#d6c18a","#c99fae","#8dbdbd","#b9af9c"]),
];

#[derive(Debug, Clone)]
struct Settings { palette: String, scope: String, preserve: bool, adjacency: bool, stable: bool }
impl Settings {
    fn parse(v: &Value) -> Self {
        let p = v["palette"].as_str().unwrap_or("cad-soft");
        let s = v["scope"].as_str().unwrap_or("all");
        Self {
            palette: if PALETTES.iter().any(|(k,_)| *k == p) {p} else {"cad-soft"}.into(),
            scope: if ["all","visible","selected","components"].contains(&s) {s} else {"all"}.into(),
            preserve: v["preserve"].as_bool().unwrap_or(true),
            adjacency: v["adjacency"].as_bool().unwrap_or(true),
            stable: v["stable"].as_bool().unwrap_or(true)
        }
    }
    fn value(&self) -> Value { json!({"palette":self.palette,"scope":self.scope,"preserve":self.preserve,"adjacency":self.adjacency,"stable":self.stable}) }
    fn colors(&self) -> &'static [&'static str] { PALETTES.iter().find(|(k,_)| *k == self.palette).unwrap().1 }
}

#[derive(Clone, Debug)]
struct Body { name: String, component: u64, visible: bool, selected: bool, protected: bool, look: Value, boxes: Vec<[[f64;3];2]> }
#[derive(Debug)]
struct Edit { body: String, look: Value }
#[derive(Debug)]
struct Plan { edits: Vec<Edit>, ledger: Value, skipped: usize }

fn initial_ledger() -> Value { json!({"version":1,"next":1,"generation":0,"records":{}}) }
fn validated_ledger(v: Value) -> Result<Value,String> {
    if v.is_null() { return Ok(initial_ledger()); }
    if v["version"] != 1 || v["next"].as_u64().unwrap_or(0) == 0 ||
       v["generation"].as_u64().is_none() || v["records"].as_object().is_none() {
        return Err("Invalid or unsupported return-color ledger; no edits were made".into());
    }
    if v["records"].as_object().unwrap().len() > 1024 { return Err("Color history exceeds prototype limit".into()); }
    Ok(v)
}
fn owned<'a>(look: &Value, ledger: &'a Value) -> Option<&'a Value> {
    let name = look["name"].as_str()?;
    if !name.starts_with(TAG) { return None; }
    let record = ledger["records"].get(name)?;
    // Exact match avoids deleting a later manual color, opacity or finish change.
    let applied=&record["applied"];
    if applied["name"]==look["name"] &&
       color(applied)==color(look) &&
       applied["opacity"].as_f64()==look["opacity"].as_f64() &&
       applied["pbr"]==look["pbr"] { Some(record) } else { None }
}
fn rgb_lab(hex: &str) -> Option<[f64;3]> {
    if hex.len() != 7 || !hex.starts_with('#') || !hex.is_ascii() {return None;}
    let mut c = [0.;3];
    for i in 0..3 {
        let v = u8::from_str_radix(&hex[1+2*i..3+2*i],16).ok()? as f64/255.;
        c[i] = if v <= 0.04045 {v/12.92} else {((v+0.055)/1.055).powf(2.4)};
    }
    let f = |x: f64| if x > 0.008856 {x.cbrt()} else {7.787*x+16./116.};
    let x = f((0.4124564*c[0]+0.3575761*c[1]+0.1804375*c[2])/0.95047);
    let y = f(0.2126729*c[0]+0.7151522*c[1]+0.0721750*c[2]);
    let z = f((0.0193339*c[0]+0.1191920*c[1]+0.9503041*c[2])/1.08883);
    Some([116.*y-16.,500.*(x-y),200.*(y-z)])
}
fn distance(a: &str,b: &str)->f64 {
    match (rgb_lab(a),rgb_lab(b)) {
        (Some(a),Some(b)) => (0..3).map(|i|(a[i]-b[i]).powi(2)).sum::<f64>().sqrt(),
        _ => 0.
    }
}
fn neighbors(a: &Body,b: &Body) -> bool {
    a.boxes.iter().any(|a| b.boxes.iter().any(|b| {
        let d = (0..3).map(|i| (a[0][i]-b[1][i]).max(b[0][i]-a[1][i]).max(0.).powi(2)).sum::<f64>().sqrt();
        d <= 0.1
    }))
}
fn hash(s: &str, generation: u64) -> u64 {
    s.bytes().fold(14695981039346656037u64 ^ generation.wrapping_mul(0x9e3779b97f4a7c15), |h,b| (h ^ u64::from(b)).wrapping_mul(1099511628211))
}
fn color(look: &Value) -> Option<String> { look["color"].as_str().filter(|s| rgb_lab(s).is_some()).map(|s|s.to_ascii_lowercase()) }
fn plan(bodies: &[Body], settings: &Settings, mut ledger: Value, action: &str) -> Result<Plan,String> {
    if bodies.len()>MAX { return Err("Prototype supports up to 100 body definitions".into()); }
    let mut edits = Vec::new();
    let mut skipped = 0;
    if action == "reset-colors" {
        for b in bodies {
            if let Some(record) = owned(&b.look,&ledger) {
                let name = b.look["name"].as_str().unwrap().to_owned();
                edits.push(Edit{body:b.name.clone(),look:record["original"].clone()});
                ledger["records"].as_object_mut().unwrap().remove(&name);
            }
        }
        return Ok(Plan{edits,ledger,skipped});
    }
    let shuffle = action == "shuffle-colors" || !settings.stable;
    if shuffle {ledger["generation"] = json!(ledger["generation"].as_u64().unwrap().wrapping_add(1));}
    let generation = ledger["generation"].as_u64().unwrap();
    let mut groups: BTreeMap<String,Vec<usize>> = BTreeMap::new();
    let mut assigned = BTreeMap::new();
    for (i,b) in bodies.iter().enumerate() {
        let target = match settings.scope.as_str() { "visible"=>b.visible, "selected"=>b.selected, _=>true };
        let managed = owned(&b.look,&ledger).is_some();
        let preserve = settings.preserve && (b.protected || (!b.look.is_null() && !managed));
        if !target || preserve || (managed && !shuffle) {
            if target {skipped+=1;}
            if let Some(c)=color(&b.look){assigned.insert(i,c);}
            continue;
        }
        let key = if settings.scope == "components" && b.component!=0 {format!("component:{}",b.component)} else {format!("body:{}",b.name)};
        groups.entry(key).or_default().push(i);
    }
    if settings.scope == "selected" && !bodies.iter().any(|b|b.selected) {
        return Err("Select a body, face, edge, or component before coloring".into());
    }
    // Sort larger groups first, then by a reproducible seeded hash.
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by_key(|(k,idx)| (std::cmp::Reverse(idx.len()),hash(k,generation)));
    for (key,indices) in groups {
        // With component scope, keep the same existing color for newly added bodies.
        let existing = if settings.scope=="components" && bodies[indices[0]].component!=0 && !shuffle {
            assigned.iter().find(|(i,_)| bodies[**i].component == bodies[indices[0]].component &&
                owned(&bodies[**i].look,&ledger).is_some()).map(|(_,c)|c.clone())
        } else {None};
        let candidate = existing.unwrap_or_else(|| {
            let neighbor_colors: Vec<&str> = assigned.iter().filter(|(j,_)|
                settings.adjacency && indices.iter().any(|i|neighbors(&bodies[*i],&bodies[**j])))
                .map(|(_,c)| c.as_str()).collect();
            let global: Vec<&str> = assigned.values().map(String::as_str).collect();
            let old: BTreeSet<String> = indices.iter().filter_map(|i|color(&bodies[*i].look)).collect();
            let score = |c: &str| {
                let repeats = global.iter().filter(|v|**v==c).count() as f64;
                let closest = |colors:&[&str]| colors.iter().map(|v|distance(c,v)).reduce(f64::min).unwrap_or(100.);
                // Strong preference for unused colors, then perceptual separation and seeded ties.
                // Shuffle avoids a previous color when another is available.
                let old_penalty = if shuffle && old.contains(c) && settings.colors().iter().any(|x|!old.contains(*x)) {10000.} else {0.};
                let adjacent_penalty = neighbor_colors.iter().filter(|v|**v==c).count() as f64 * 2000.;
                -old_penalty-adjacent_penalty-(if repeats>0. {1000.+repeats} else {0.})
                    +closest(&neighbor_colors)*2.+closest(&global)
                    +(hash(&format!("{key}:{c}"),generation)%1000) as f64/1000.
            };
            settings.colors().iter().max_by(|a,b| score(a).total_cmp(&score(b))).unwrap().to_string()
        });
        for i in indices {
            let b=&bodies[i];
            let (name,original) = match owned(&b.look,&ledger) {
                Some(r)=>(b.look["name"].as_str().unwrap().to_string(),r["original"].clone()),
                None=>{
                    let next=ledger["next"].as_u64().unwrap();
                    if next==u64::MAX { return Err("Color history counter exhausted".into()); }
                    ledger["next"]=json!(next+1);
                    (format!("{TAG}{next}"),b.look.clone())
                }
            };
            let look=json!({"name":name,"color":candidate,"opacity":1});
            ledger["records"][&name] = json!({"original":original,"applied":look});
            if ledger["records"].as_object().unwrap().len()>1024 {return Err("Color history is full; reset managed colors before continuing".into());}
            if b.look!=look {edits.push(Edit{body:b.name.clone(),look});}
            assigned.insert(i,candidate.clone());
        }
    }
    Ok(Plan{edits,ledger,skipped})
}

#[cfg(target_arch="wasm32")]
mod bridge {
    use super::*;
    wit_bindgen::generate!({path:"wit",world:"command-dialog-plugin"});
    use craft::plugin::{commands,control,user_storage};
    use craft::plugin::types::{FieldFailure,PluginError};
    use exports::craft::plugin::{entry,dialog_provider};
    struct Plugin;
    fn invalid(field:&str,reason:impl ToString)->PluginError {PluginError::InvalidInput(FieldFailure{field:field.into(),reason:reason.to_string()})}
    fn run(id:&str,p:Value)->Result<Value,PluginError>{
        if control::cancelled(){return Err(PluginError::Cancelled);}
        let reply=commands::run(id,&p.to_string())?;
        serde_json::from_str(&reply).map_err(|e|invalid(id,e))
    }
    fn list<'a>(v:&'a Value,key:&str)->Result<&'a Vec<Value>,PluginError>{
        v[key].as_array().ok_or_else(||invalid(key,"Expected a list in the SolidCraft response"))
    }
    fn settings()->Result<Settings,PluginError>{
        let value=match user_storage::get("settings")? {Some(s)=>serde_json::from_str(&s).map_err(|e|invalid("settings",e))?,None=>Value::Null};
        Ok(Settings::parse(&value))
    }
    fn bbox(v:&Value)->Option<[[f64;3];2]> {
        let point=|v:&Value| Some([v[0].as_f64()?,v[1].as_f64()?,v[2].as_f64()?]);
        Some([point(&v["min"])?,point(&v["max"])?])
    }
    fn snapshot(s:&Settings,reset:bool)->Result<Vec<Body>,PluginError> {
        let doc=run("document.inspect",json!({"bodies":true,"timeline":false,"measure":false,"sketch_counts":false}))?;
        let components=run("component.list",json!({}))?;
        let looks=run("appearance.list",json!({"active_only":true}))?;
        let names=run("inspect.measure",json!({"names_only":true,"limit":101}))?;
        let defs=list(&doc,"bodies")?;
        if defs.len()>MAX || names["body_count"].as_u64().unwrap_or(101)>100 {
            return Err(invalid("design","Prototype supports up to 100 body definitions and occurrences"));
        }
        let mut world=BTreeMap::new();
        for row in list(&names,"bodies")? {
            if let (Some(n),Some(d))=(row["name"].as_str(),row["definition"].as_str()){world.insert(n.to_string(),d.to_string());}
        }
        let comps=list(&components,"components")?;
        let mut owner=BTreeMap::new();
        let mut occ=BTreeMap::new();
        for c in comps {
            let id=c["id"].as_u64().unwrap_or(0);
            for b in list(c,"bodies")? {if let Some(n)=b.as_str(){owner.insert(n.to_string(),id);}}
            for o in list(c,"occurrences")? {if let Some(oid)=o["id"].as_u64(){occ.insert(oid,id);}}
        }
        let mut selection=BTreeSet::new();
        let mut sel_components=BTreeSet::new();
        if s.scope=="selected" && !reset {
            let selected=run("selection.get",json!({"detail":true}))?;
            for item in list(&selected,"items")? {
                if let Some(n)=item["body"].as_str().or_else(|| if item["kind"]=="body"{item["name"].as_str()}else{None}) {
                    selection.insert(world.get(n).cloned().unwrap_or_else(||n.into()));
                }
                if let Some(id)=item["id"].as_u64() {
                    let kind=item["kind"].as_str().unwrap_or("");
                    if kind=="feature" {
                        for b in defs {if b["feature"].as_u64()==Some(id){if let Some(n)=b["name"].as_str(){selection.insert(n.into());}}}
                    }
                    if ["component","occurrence","instance"].contains(&kind) {sel_components.insert(*occ.get(&id).unwrap_or(&id));}
                }
            }
            // Include nested component definitions selected through an assembly occurrence.
            loop {
                let before=sel_components.len();
                for c in comps {
                    if c["parent"].as_u64().is_some_and(|p|sel_components.contains(&p)){
                        if let Some(id)=c["id"].as_u64(){sel_components.insert(id);}
                    }
                }
                if before==sel_components.len(){break;}
            }
        }
        let mut boxes:BTreeMap<String,Vec<[[f64;3];2]>>=BTreeMap::new();
        if s.adjacency && !reset && !defs.is_empty() {
            let measured=run("inspect.measure",json!({"limit":101}))?;
            for b in list(&measured,"bodies")? {
                if let (Some(n),Some(bb))=(b["name"].as_str(),bbox(&b["bbox"])){
                    boxes.entry(world.get(n).cloned().unwrap_or_else(||n.into())).or_default().push(bb);
                }
            }
        }
        let explicit=looks["bodies"].as_object().ok_or_else(||invalid("appearance.list","Missing body appearance map"))?;
        let mut protected=BTreeSet::new();
        for l in list(&looks,"in_design")? {
            for b in l["imported_bodies"].as_array().into_iter().flatten(){if let Some(n)=b.as_str(){protected.insert(n.to_string());}}
            for b in l["imported_faces"].as_array().into_iter().flatten().chain(l["faces"].as_array().into_iter().flatten()){
                if let Some(n)=b["body"].as_str(){protected.insert(n.to_string());}
            }
        }
        let mut result=Vec::new();
        for b in defs {
            let name=b["name"].as_str().ok_or_else(||invalid("document.inspect","Missing body name"))?.to_owned();
            let name=world.get(&name).cloned().unwrap_or(name);
            if result.iter().any(|b:&Body|b.name==name){continue;}
            let component=*owner.get(&name).unwrap_or(&0);
            let mut custom=protected.contains(&name);
            if s.preserve && !reset {
                let chain=run("appearance.chain",json!({"target":{"body":name}}))?;
                for step in list(&chain,"steps")?{
                    if step["step"]=="component" && !step["look"].is_null(){custom=true;}
                }
            }
            result.push(Body{name:name.clone(),component,visible:b["visible"].as_bool().unwrap_or(false),
                selected:selection.contains(&name)||sel_components.contains(&component),protected:custom,
                look:explicit.get(&name).cloned().unwrap_or(Value::Null),boxes:boxes.remove(&name).unwrap_or_default()});
        }
        Ok(result)
    }
    impl entry::Guest for Plugin{
        fn execute(entry:String,params:String)->Result<String,PluginError>{
            if entry=="color-settings" {
                let params:Value=serde_json::from_str(&params).map_err(|e|invalid("params",e))?;
                let s=Settings::parse(&params).value();
                user_storage::set("settings",&s.to_string())?;
                return Ok(json!({"settings":s}).to_string());
            }
            if !["auto-color","shuffle-colors","reset-colors"].contains(&entry.as_str()) {return Err(invalid("entry","Unknown entry"));}
            let s=settings()?;
            let ledger=validated_ledger(run("storage.get",json!({}))?["document"].clone()).map_err(|e|invalid("ledger",e))?;
            let bodies=snapshot(&s,entry=="reset-colors")?;
            let p=plan(&bodies,&s,ledger.clone(),&entry).map_err(|e|invalid("design",e))?;
            for e in &p.edits {
                let mut args=json!({"bodies":[e.body],"color":null});
                if !e.look.is_null(){
                    for k in ["name","color","opacity","pbr"]{
                        if let Some(v)=e.look.get(k){args[k]=v.clone();}
                    }
                }
                run("appearance.assign",args)?;
            }
            if p.ledger!=ledger {run("storage.set",json!({"document":p.ledger}))?;}
            Ok(json!({"changed":p.edits.len(),"skipped":p.skipped,"body_definitions":bodies.len(),"palette":s.palette}).to_string())
        }
    }
    impl dialog_provider::Guest for Plugin{
        fn update_fields(entry:String,_values:String)->Result<String,PluginError>{
            if entry!="color-settings" {return Ok("{}".into());}
            let saved=settings()?.value();
            let fields:serde_json::Map<String,Value>=saved.as_object().unwrap().iter().map(|(k,v)|(k.clone(),json!({"default":v}))).collect();
            Ok(Value::Object(fields).to_string())
        }
    }
    export!(Plugin);
}

#[cfg(test)]
mod tests{
    use super::*;
    fn body(name:&str)->Body{Body{name:name.into(),component:0,visible:true,selected:false,protected:false,look:Value::Null,boxes:vec![]}}
    fn apply(b:&mut[Body],p:&Plan){for e in &p.edits{b.iter_mut().find(|b|b.name==e.body).unwrap().look=e.look.clone();}}
    fn default_settings()->Settings{Settings::parse(&Value::Null)}
    #[test] fn distinct_stable_and_shuffle(){
        let mut b=[body("A"),body("B"),body("C")];
        let s=default_settings();
        let p=plan(&b,&s,initial_ledger(),"auto-color").unwrap();
        assert_eq!(p.edits.len(),3);
        assert_eq!(p.edits.iter().map(|e|e.look["color"].as_str().unwrap()).collect::<BTreeSet<_>>().len(),3);
        apply(&mut b,&p);
        b[0].look["opacity"]=json!(1.0); // host serializes f64, unlike our planned integer
        assert!(plan(&b,&s,p.ledger.clone(),"auto-color").unwrap().edits.is_empty());
        let q=plan(&b,&s,p.ledger,"shuffle-colors").unwrap();
        assert_eq!(q.edits.len(),3);
    }
    #[test] fn preserve_and_reset(){
        let mut b=[body("A"),body("B")];
        let original=json!({"name":"My finish","color":"#101010","opacity":0.5});
        b[0].look=original.clone();
        let mut s=default_settings();
        assert_eq!(plan(&b,&s,initial_ledger(),"auto-color").unwrap().edits.len(),1);
        s.preserve=false;
        let p=plan(&b,&s,initial_ledger(),"auto-color").unwrap();
        apply(&mut b,&p);
        let reset=plan(&b,&s,p.ledger.clone(),"reset-colors").unwrap();
        assert_eq!(reset.edits[0].look,original);
        assert!(reset.edits[1].look.is_null());
        b[1].look["opacity"]=json!(0.7);
        assert_eq!(plan(&b,&s,p.ledger,"reset-colors").unwrap().edits.len(),1);
    }
    #[test] fn scope_and_component(){
        let mut b=[body("A"),body("B"),body("C")];b[0].visible=false;b[1].selected=true;
        let mut s=default_settings();s.scope="visible".into();
        assert_eq!(plan(&b,&s,initial_ledger(),"auto-color").unwrap().edits.len(),2);
        s.scope="selected".into();
        assert_eq!(plan(&b,&s,initial_ledger(),"auto-color").unwrap().edits[0].body,"B");
        b[1].selected=false;assert!(plan(&b,&s,initial_ledger(),"auto-color").is_err());
        b[0].component=42;b[1].component=42;s.scope="components".into();
        let p=plan(&b,&s,initial_ledger(),"auto-color").unwrap();
        let ca=p.edits.iter().find(|e|e.body=="A").unwrap().look["color"].clone();
        assert_eq!(ca,p.edits.iter().find(|e|e.body=="B").unwrap().look["color"]);
    }
    #[test] fn adjacency_and_protection(){
        let mut a=body("A");let mut b=body("B");
        a.boxes.push([[0.,0.,0.],[10.,10.,10.]]);
        b.boxes.push([[10.05,0.,0.],[20.,10.,10.]]);
        assert!(neighbors(&a,&b));
        assert!(distance("#ff0000","#00ff00")>distance("#ff0000","#ff0101"));
        a.protected=true;
        let p=plan(&[a,b],&default_settings(),initial_ledger(),"auto-color").unwrap();
        assert_eq!(p.edits.len(),1);
    }
}
