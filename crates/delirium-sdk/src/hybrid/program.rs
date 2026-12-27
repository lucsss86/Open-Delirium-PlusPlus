use super::*;
#[derive(Clone,PartialEq)]
struct Node { name:&'static str, params:Vec<(&'static str,Value)> }
#[derive(Default)]
pub(super) struct Program { rows:Vec<Vec<Node>>, live:Vec<Node> }
impl Program {
    // A foreign task may have already replaced our messages. Forget the old
    // ownership rather than issuing stop messages into the new task.
    pub(super) fn yield_ownership(&mut self) { self.live.clear(); }

    pub(super) fn contains(&self,name:&str)->bool { self.rows.iter().flatten().any(|n|n.name==name) }
    pub(super) fn step(&mut self,a:&mut Agent,b:&Build,w:&Collision,state:usize,enabled:bool) {
        let mut next=if enabled { self.rows.get(state).cloned().unwrap_or_default() } else { Vec::new() };
        // Authored networks cannot override the airborne-only windmill gate.
        next.retain(|n| n.name != "armsWindmillAdaptive" || state == 2);
        for n in &self.live {
            if !next.iter().any(|candidate|candidate.name==n.name) && matches!(n.name,"armsWindmillAdaptive"|"bodyBalance"|"bodyFoetal"|"bodyRollUp"|"catchFall"|"grab"|"headLook"|"pointArm"|"rollDownStairs"|"stayUpright") {
                nm::send_task_msgs(a,b,w,&[(n.name,vec![("start",Value::Bool(false))])]);
            }
        }
        for n in &next {
            if !self.live.contains(n)||n.name=="stayUpright" {
                let params=n.params.iter().map(|(k,v)|(*k,v.clone())).collect();
                nm::send_task_msgs(a,b,w,&[(n.name,params)]);
            }
        }
        self.live=next;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nm_agent_network_program(a:*mut NmAgent,source:*const c_char)->i32 {
    let a=agent!(a);
    let Some(raw)= (unsafe{text(source)}) else{return fail(NM_E_ARG,"missing program")};
    let Ok(rows)=serde_json::from_str::<Vec<Vec<serde_json::Value>>>(raw) else{return fail(NM_E_ARG,"invalid program JSON")};
    if rows.len()!=5||rows.iter().map(Vec::len).sum::<usize>()>128{return fail(NM_E_ARG,"invalid program dimensions")}
    let mut program=Vec::new();
    for row in rows {
        let mut nodes=Vec::new();
        for node in row {
            let Some(name)=node["name"].as_str() else{return fail(NM_E_ARG,"missing behavior")};
            let Some(message)=msg::find(name) else{return fail(NM_E_ARG,"unknown behavior")};
            let mut ps=vec![("start",Value::Bool(true))];
            if let Some(params)=node["params"].as_object(){
                for (key,val) in params {
                    if key=="start"{let Some(v)=val.as_bool() else{return fail(NM_E_ARG,"invalid start")};ps[0].1=Value::Bool(v);continue}
                    let Some(p)=message.params.iter().find(|p|p.name==key) else{return fail(NM_E_ARG,"unknown parameter")};
                    let value=match val {serde_json::Value::String(s)=>s.clone(),serde_json::Value::Array(v)=>v.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(","),v=>v.to_string()};
                    let Some(v)=msg::parse_value(p.kind,&value) else{return fail(NM_E_ARG,"invalid parameter")};
                    ps.push((p.name,v));
                }
            }
            if !nodes.iter().any(|n:&Node|n.name==name){nodes.push(Node{name:message.name,params:ps});}
        }
        program.push(nodes);
    }
    a.more.network.program.rows=program;0
}
