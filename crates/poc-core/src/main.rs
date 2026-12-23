use std::{env,path::PathBuf};
fn main(){
    let args:Vec<_>=env::args_os().collect();
    if args.len()!=3{eprintln!("usage: auditos-poc-core <python executable> <repository root>");std::process::exit(2)}
    match auditos_poc_core::probe(&PathBuf::from(&args[1]),&PathBuf::from(&args[2])){
        Ok(s)=>print!("{s}"),Err(e)=>{eprintln!("{e}");std::process::exit(1)}
    }
}
