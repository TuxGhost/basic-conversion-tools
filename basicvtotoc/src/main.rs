use std::fs::{OpenOptions ,File};
use std::io::{Write};
use std::env::{self};
use std::collections::{HashMap, HashSet};

fn main(){    
    let mut dictionary = HashMap::new();    
    let args: Vec<String> = env::args().collect();    
    for i in (1..args.len()).step_by(1){        
        if args[i].starts_with('-'){
            dictionary.insert(args[i].clone(),args[i+1].clone());            
        }else{
            dictionary.insert(args[i].clone(), args[i].clone());            
        }        
    }    
    process(dictionary);
}

fn process(commandos: HashMap<String,String>){    
    let headers: Vec<String> = Vec::new();
    let mut opcodes: Vec<String> = Vec::new();
    let mut commando = commandos.get("-f").cloned().unwrap_or_default();    
    let mut number_list: Vec<u8> = Vec::new();
    let mut text_list: Vec<String> = Vec::new();
    let mut libraries: HashSet<String> = HashSet::new();
    let content = std::fs::read_to_string(&commando).expect("Kan bestand niet lezen");
    let lijnen: Vec<&str> = content.lines().collect();
    let mut outputfile: Option<File> = None;
    if commandos.contains_key("-o") {
        //let filename = commandos.get("-o"); 
        if let Some(filename)= commandos.get("-o") {
            outputfile = Some(OpenOptions::new().create(true).write(true).truncate(true).open(filename).expect("cannot create file")
        );
        }
    }
    
    for lijn in lijnen {
        let mut output: bool = false;
        if commandos.contains_key("basic"){                
            println!("{lijn}");                     
            output = true;
        }        
        if commandos.contains_key("justbasic"){
            let result = translate_basic(lijn);        
            println!("{result}");
            output = true;
        }
        if commandos.contains_key("c"){
            let result = translate_basic(lijn);                     
            let (opcode,library, numbers,texts  ) = translate_c(result);
            opcodes.push(opcode);            
            for number in numbers {
                number_list.push(number);
            }
            for text in texts {
                text_list.push(text);
            }
            if !libraries.contains(&library){
                if &library != &"" {
                    libraries.insert(library);
                }                
            }            
            output = true;
        }
        if output == false{            
                println!("{lijn}");            
        }
    }

    if commandos.contains_key("c"){
        // c-header files
        for library in libraries {
            if let Some(file) = outputfile.as_mut(){
                let _ = writeln!(file,"#include <{library}>");
            }else{
                println!("#include <{library}")
            }    
        }
        // main
        if let Some(file) = outputfile.as_mut(){
            let _ = writeln!(file,"int main(void) {{");
        }else{
            println!("int main(void) {{");
        }
        // write general data blocks
        // write number memory block
        let qty_n = number_list.len();
        if let Some(file) = outputfile.as_mut(){
            let _ = writeln!(file,"int number[{qty_n}] = {{");
        }else{
            println!("  int[] numbers[] = {{");
        }
        for (_, number) in number_list.iter().enumerate() {
            if let Some(file) = outputfile.as_mut(){                
                let _ = write!(file," {number}");
            }else{
                println!("  {number}");
            }   
        }
        if let Some(file) = outputfile.as_mut(){
           let _ = writeln!(file,"  }};");
        }else{
            println!(" }};");
        }
         // write text memory block
        /*let qty_t = text_list.len();
        if let Some(file) = outputfile.as_mut(){
            writeln!(file,"string number[{qty_t}] {{");
        }else{
            println!("  string text[{qty_t}] {{");
        }
        for (i, text) in text_list.iter().enumerate() {
            if let Some(file) = outputfile.as_mut(){                
                write!(file," {text}");
            }else{
                println!("  {text}");
            }   
        }
        if let Some(file) = outputfile.as_mut(){
            writeln!(file,"  }}");
        }else{
            println!(" }}");
        }*/
        // write program logic
        for lijn in opcodes {            
            if let Some(file) = outputfile.as_mut(){
                    let _ = writeln!(file,"{lijn}");
            }else{
                println!("  {lijn}");
            }
        }
        // Write end statement
        if let Some(file) = outputfile.as_mut(){
            let _ = writeln!(file,"}}");
        }else{
            println!("}}");
        }
    }

}
// Translate to basic without rownumbers
fn translate_basic(sourceline: &str) -> &str {
    let delen: Option<(&str, &str)> = sourceline.split_once(' ');
    let r = delen.map_or(sourceline, |(_, rest)| rest);
    return r;
}
// Translate to C line info
fn translate_c(source_line: &str) -> (String,String, Vec<u8>,Vec<String>){
    let numbers: Vec<u8> = Vec::new();
    let texts: Vec<String> = Vec::new();
    let mut c_line = String::from("// ") + &source_line;
    let mut lib: String = "".to_string();

    //let mut words = source_line.split(" ");    
    //let function = words.next();
     if let Some((functionname,  rest)) = source_line.split_once(' '){
        let result = match functionname  {
            "PRINT" => tr_printf(rest),
            "REM" => tr_rem(rest),
            _ => ("/// ".to_string() + source_line,"".to_string())
        };
        c_line = result.0.clone();
        lib = result.1.clone();
     }
    (c_line,lib,numbers,texts)
}

fn tr_printf(line: &str) -> (String,String) {
    let format = line.replace('"',"\\\"");
    let fn1: String = "printf(\"".to_string() + &format + "\");";
    
    return (fn1 , "stdio.h".to_string())
}
fn tr_rem(line: &str) -> (String,String){    
    let fn1: String = "//  ".to_string() + line;
    return (fn1 , "".to_string())
}