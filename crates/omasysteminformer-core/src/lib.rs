use serde::Serialize;
use std::collections::HashMap;
use std::fs;
#[derive(Serialize,Clone)] pub struct Proc{pub pid:i32,pub ppid:i32,pub name:String,pub cmd:String,pub user:String,pub state:String,pub cpu:f64,pub rss_mb:f64,pub threads:i64}
#[derive(Serialize,Clone)] pub struct Port{pub proto:String,pub local:String,pub port:u16,pub remote:String,pub state:String,pub pid:i32,pub name:String,pub cmd:String}
#[derive(Serialize)] pub struct Sys{pub host:String,pub os:String,pub kernel:String,pub uptime_s:f64,pub load:[f64;3],pub mem_total_mb:f64,pub mem_avail_mb:f64,pub cpu_count:usize}
fn read(p:&str)->String{fs::read_to_string(p).unwrap_or_default()}
fn users()->HashMap<u32,String>{let mut m=HashMap::new();for l in read("/etc/passwd").lines(){let f:Vec<&str>=l.split(':').collect();if f.len()>2{if let Ok(u)=f[2].parse(){m.insert(u,f[0].into());}}}m}
pub fn processes()->Vec<Proc>{
 let um=users();let hz=100f64;let up: f64=read("/proc/uptime").split_whitespace().next().and_then(|x|x.parse().ok()).unwrap_or(0.0);
 let mut out=vec![];
 for e in fs::read_dir("/proc").into_iter().flatten().flatten(){
  let pid:i32=match e.file_name().to_string_lossy().parse(){Ok(v)=>v,Err(_)=>continue};
  let stat=read(&format!("/proc/{pid}/stat"));if stat.is_empty(){continue}
  let (Some(lp),Some(rp))=(stat.find('('),stat.rfind(')')) else{continue};
  let name=stat[lp+1..rp].to_string();let f:Vec<&str>=stat[rp+2..].split_whitespace().collect();
  if f.len()<20{continue}
  let ppid:f64=f[1].parse().unwrap_or(0.0);let ut:f64=f[11].parse().unwrap_or(0.0);let st:f64=f[12].parse().unwrap_or(0.0);
  let start:f64=f[19].parse().unwrap_or(0.0)/hz;let threads:i64=f[17].parse().unwrap_or(0);
  let elapsed=(up-start).max(0.01);let cpu=((ut+st)/hz/elapsed*100.0).min(9999.0);
  let status=read(&format!("/proc/{pid}/status"));
  let mut rss=0f64;let mut uid=0u32;
  for l in status.lines(){if l.starts_with("VmRSS:"){rss=l.split_whitespace().nth(1).and_then(|x|x.parse().ok()).unwrap_or(0.0)/1024.0}
   if l.starts_with("Uid:"){uid=l.split_whitespace().nth(1).and_then(|x|x.parse().ok()).unwrap_or(0)}}
  let cmd=read(&format!("/proc/{pid}/cmdline")).replace('\0'," ").trim().to_string();
  out.push(Proc{pid,ppid:ppid as i32,name,cmd:if cmd.is_empty(){format!("[{}]",stat[lp+1..rp].to_string())}else{cmd},
   user:um.get(&uid).cloned().unwrap_or(uid.to_string()),state:f[0].into(),cpu,rss_mb:rss,threads});
 }
 out.sort_by(|a,b|b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));out
}
fn inode_pid(needed:&std::collections::HashSet<String>)->HashMap<String,(i32,String,String)>{
 let mut m=HashMap::new();let mut info:HashMap<i32,(String,String)>=HashMap::new();
 for e in fs::read_dir("/proc").into_iter().flatten().flatten(){
  let pid:i32=match e.file_name().to_string_lossy().parse(){Ok(v)=>v,Err(_)=>continue};
  for fd in fs::read_dir(format!("/proc/{pid}/fd")).into_iter().flatten().flatten(){
   if let Ok(t)=fs::read_link(fd.path()){let s=t.to_string_lossy().to_string();
    if let Some(i)=s.strip_prefix("socket:["){let inode=i.trim_end_matches(']');
     if needed.contains(inode)&&!m.contains_key(inode){
      let (name,cmd)=info.entry(pid).or_insert_with(||(read(&format!("/proc/{pid}/comm")).trim().to_string(),
        read(&format!("/proc/{pid}/cmdline")).replace('\0'," ").trim().to_string())).clone();
      m.insert(inode.to_string(),(pid,name,cmd));
      if m.len()>=needed.len(){return m}
     }}}}
 }
 m
}
fn hexip(h:&str,v6:bool)->String{
 if !v6{if h.len()==8{let b=(0..4).map(|i|u8::from_str_radix(&h[i*2..i*2+2],16).unwrap_or(0)).collect::<Vec<_>>();
  return format!("{}.{}.{}.{}",b[3],b[2],b[1],b[0]);}return h.into()}
 // tcp6: 4 words little-endian each
 let mut bytes=vec![];for w in 0..4{for i in (0..4).rev(){bytes.push(u8::from_str_radix(&h[w*8+i*2..w*8+i*2+2],16).unwrap_or(0));}}
 let a:Vec<String>=(0..8).map(|i|format!("{:x}",((bytes[i*2] as u16)<<8)|bytes[i*2+1] as u16)).collect();
 let s=a.join(":");if s=="0:0:0:0:0:0:0:0"{"::".into()}else if s=="0:0:0:0:0:0:0:1"{"::1".into()}else{s}
}
fn tcp_state(s:&str)->&str{match s{"01"=>"ESTABLISHED","02"=>"SYN_SENT","03"=>"SYN_RECV","04"=>"FIN_WAIT1","05"=>"FIN_WAIT2","06"=>"TIME_WAIT","07"=>"CLOSE","08"=>"CLOSE_WAIT","09"=>"LAST_ACK","0A"=>"LISTEN","0B"=>"CLOSING",_=>"?"}}
pub fn ports()->Vec<Port>{
 let mut raw:Vec<(String,String,u16,String,String,String)>=vec![];
 let mut needed=std::collections::HashSet::new();
 for (file,proto,v6) in [("/proc/net/tcp","TCP",false),("/proc/net/tcp6","TCP6",true),("/proc/net/udp","UDP",false),("/proc/net/udp6","UDP6",true)]{
  for l in read(file).lines().skip(1){let f:Vec<&str>=l.split_whitespace().collect();if f.len()<10{continue}
   let (lip,lp)=f[1].split_once(':').unwrap_or(("","0"));let (rip,rp)=f[2].split_once(':').unwrap_or(("","0"));
   let port=u16::from_str_radix(lp,16).unwrap_or(0);let rport=u16::from_str_radix(rp,16).unwrap_or(0);
   let state=if proto.starts_with("TCP"){tcp_state(f[3]).into()}else if f[3]=="07"{"UNCONN".into()}else{"ESTAB".into()};
   needed.insert(f[9].to_string());
   raw.push((proto.into(),format!("{}:{}",hexip(lip,v6),port),port,
    if rport==0{"-".into()}else{format!("{}:{}",hexip(rip,v6),rport)},state,f[9].to_string()));
  }
 }
 let im=inode_pid(&needed);
 let mut out:Vec<Port>=raw.into_iter().map(|(proto,local,port,remote,state,inode)|{
  let (pid,name,cmd)=im.get(&inode).cloned().unwrap_or((0,"(권한 없음/커널)".into(),"".into()));
  Port{proto,local,port,remote,state,pid,name,cmd}}).collect();
 out.sort_by(|a,b|a.port.cmp(&b.port).then(a.proto.cmp(&b.proto)));out
}
pub fn kill(pid:i32,force:bool)->Result<String,String>{
 if pid<=1{return Err("PID 1 이하는 종료할 수 없습니다".into())}
 if pid==std::process::id() as i32{return Err("자기 자신은 종료할 수 없습니다".into())}
 let sig=if force{libc::SIGKILL}else{libc::SIGTERM};
 let r=unsafe{libc::kill(pid,sig)};
 if r==0{Ok(format!("PID {pid} 에 {} 보냈습니다",if force{"강제 종료(SIGKILL)"}else{"종료(SIGTERM)"}))}
 else{Err(format!("종료 실패: {}",std::io::Error::last_os_error()))}
}
pub fn system()->Sys{
 let mi=read("/proc/meminfo");let mut tot=0f64;let mut av=0f64;
 for l in mi.lines(){if l.starts_with("MemTotal:"){tot=l.split_whitespace().nth(1).and_then(|x|x.parse().ok()).unwrap_or(0.0)/1024.0}
  if l.starts_with("MemAvailable:"){av=l.split_whitespace().nth(1).and_then(|x|x.parse().ok()).unwrap_or(0.0)/1024.0}}
 let la:Vec<f64>=read("/proc/loadavg").split_whitespace().take(3).filter_map(|x|x.parse().ok()).collect();
 Sys{host:read("/etc/hostname").trim().into(),
  os:read("/etc/os-release").lines().find(|l|l.starts_with("PRETTY_NAME=")).map(|l|l.trim_start_matches("PRETTY_NAME=").trim_matches('"').into()).unwrap_or_default(),
  kernel:read("/proc/sys/kernel/osrelease").trim().into(),
  uptime_s:read("/proc/uptime").split_whitespace().next().and_then(|x|x.parse().ok()).unwrap_or(0.0),
  load:[*la.get(0).unwrap_or(&0.0),*la.get(1).unwrap_or(&0.0),*la.get(2).unwrap_or(&0.0)],
  mem_total_mb:tot,mem_avail_mb:av,cpu_count:read("/proc/cpuinfo").matches("processor").count()}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn ports_parse(){let p=ports();assert!(p.iter().all(|x|x.port>0||x.local.contains(':')));}
 #[test]fn procs_parse(){assert!(!processes().is_empty());}
 #[test]fn kill_guard(){assert!(kill(1,true).is_err());}
}
#[derive(Serialize,Clone)] pub struct Temp{pub kind:String,pub name:String,pub label:String,pub celsius:f64}
#[derive(Serialize,Clone)] pub struct Iface{pub name:String,pub state:String,pub link_mbps:i64,pub rx_bytes:u64,pub tx_bytes:u64,pub rx_packets:u64,pub tx_packets:u64,pub errors:u64}
#[derive(Serialize)] pub struct Hw{pub temps:Vec<Temp>,pub ifaces:Vec<Iface>,pub ts:f64}
pub fn hw_status()->Hw{
 let mut temps=vec![];
 for base in ["/sys/class/hwmon","/sys/class/nvme"]{
  for e in fs::read_dir(base).into_iter().flatten().flatten(){
   let dir=if base.ends_with("nvme"){e.path().join("hwmon")}else{e.path()};
   let mut dirs=vec![dir.clone()];
   if base.ends_with("nvme"){for h in fs::read_dir(&dir).into_iter().flatten().flatten(){dirs.push(h.path());}}
   for d in dirs{
    let name=read(&d.join("name").to_string_lossy()).trim().to_string();
    if name.is_empty(){continue}
    for f in fs::read_dir(&d).into_iter().flatten().flatten(){
     let fnm=f.file_name().to_string_lossy().to_string();
     if fnm.starts_with("temp")&&fnm.ends_with("_input"){
      if let Ok(milli)=read(&f.path().to_string_lossy()).trim().parse::<f64>(){
       let label=read(&d.join(fnm.replace("_input","_label")).to_string_lossy()).trim().to_string();
       let kind=match name.as_str(){"coretemp"|"k10temp"|"zenpower"|"cpu_thermal"=>"CPU",
        "amdgpu"|"nvidia"|"i915"|"xe"=>"GPU","nvme"|"drivetemp"=>"디스크",_=>"기타"}.to_string();
       temps.push(Temp{kind,name:name.clone(),label:if label.is_empty(){fnm.clone()}else{label},celsius:milli/1000.0});
      }
     }
    }
   }
  }
 }
 temps.sort_by(|a,b|a.kind.cmp(&b.kind).then(b.celsius.partial_cmp(&a.celsius).unwrap_or(std::cmp::Ordering::Equal)));
 temps.dedup_by(|a,b|a.kind==b.kind&&a.name==b.name&&a.label==b.label);
 let mut ifaces=vec![];
 for l in read("/proc/net/dev").lines().skip(2){
  let Some((name,rest))=l.split_once(':') else{continue};
  let name=name.trim().to_string();if name=="lo"{continue}
  let f:Vec<u64>=rest.split_whitespace().filter_map(|x|x.parse().ok()).collect();
  if f.len()<16{continue}
  let state=read(&format!("/sys/class/net/{name}/operstate")).trim().to_string();
  let link: i64=read(&format!("/sys/class/net/{name}/speed")).trim().parse().unwrap_or(-1);
  ifaces.push(Iface{name,state,link_mbps:link,rx_bytes:f[0],tx_bytes:f[8],rx_packets:f[1],tx_packets:f[9],errors:f[2]+f[10]});
 }
 ifaces.sort_by(|a,b|b.rx_bytes.cmp(&a.rx_bytes));
 Hw{temps,ifaces,ts:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d|d.as_secs_f64()).unwrap_or(0.0)}
}
