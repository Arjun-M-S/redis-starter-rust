use std::collections::HashMap;
use std::io::{self, BufWriter, Write , BufReader , BufRead};
use std::fs::{File, OpenOptions};
use std::sync::{Arc, Mutex};


pub struct Aof{
    file : BufWriter<File>
}


impl Aof {

    pub fn new(filename : &str) -> io::Result<Self>{
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .write(true)
            .open(filename)?;


        Ok(Aof{
            file: BufWriter::new(file),
        })
    }


    pub fn write(&mut self, key : &str , value : &str) -> io::Result<()>{
        let command = format!(
            "*3\r\n$3\r\nSET\r\n${}\r\n{}\r\n${}\r\n{}\r\n" , key.len() , key , value.len() , value
        );

        self.file.write_all(command.as_bytes())?;
        // self.file.flush()?;
        Ok(())
    }
    
    pub fn load(filename : &str , db : Arc<Mutex<HashMap<String , String>>>) -> io::Result<()>{
        let file = File::open(filename).expect("Failed to open AOF file");
        let reader = BufReader::new(file);
        let mut lines = reader.lines();
        while let Some(line) = lines.next() {
            let line = line.expect("Read The complete File");
            if line.starts_with("*"){
                let _ = lines.next();
                let _ = lines.next();
                let _ = lines.next();
                let key = lines.next().transpose().expect("Failed to read key string");
                let _ = lines.next();
                let value = lines.next().transpose().expect("Failed to read value string");
                if let (Some(k) , Some(v) ) = (key , value){
                    let mut db_lock = db.lock().unwrap();
                    db_lock.insert(k.clone(), v.clone());
                }
            }
        }


        Ok(())

    }
}