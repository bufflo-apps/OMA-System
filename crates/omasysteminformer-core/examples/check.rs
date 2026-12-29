fn main(){let a:Vec<String>=std::env::args().collect();
 if a.len()>2&&a[1]=="kill"{println!("{:?}",omasysteminformer_core::kill(a[2].parse().unwrap(),true));return}
 for p in omasysteminformer_core::ports(){if p.state=="LISTEN"||p.state=="UNCONN"{println!("{} {} {} {} {}",p.proto,p.local,p.state,p.pid,p.name)}}
}
