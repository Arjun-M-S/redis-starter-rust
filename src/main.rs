mod aof;
use std::{collections::HashMap, str, sync::{Arc, Mutex}};
use tokio::net::{TcpListener ,  TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
type Db = Arc<Mutex<HashMap<String , String>>>;
use aof::Aof;

enum Command{
    Get(String),
    Set(String , String),
    Ping(),
    Commanddocs(),
    Invalid
}

#[tokio::main]
async fn main(){
    let listener = TcpListener::bind("127.0.0.1:6379").await;
    let db: Db = Arc::new(Mutex::new(HashMap::new()));


    if let Err(e) = Aof::load("logs.txt", db.clone()){
        println!("Failed to read from AOF file : {e}");
    }

    let aof_file = Arc::new(Mutex::new(Aof::new("logs.txt").expect("Failed to create AOF File")));


    
    match listener{
        Ok(listener) => {
            loop{

                let db_clone = db.clone();
                let aof_clone = aof_file.clone();
                match listener.accept().await{
                    Ok((socket,_)) =>{
                        tokio::spawn(async move{
                            process(socket , db_clone, aof_clone).await;
                        });
                    }

                    Err(_) => {
                        // println!("There was an error accepting connections : {e}");
                    }
                }
            }
        }
        Err(_) => {
            // println!("There was an error during binding the Listener : {error}");
        } 
    }
}

async fn process(mut socket : TcpStream ,  db :Arc<Mutex<HashMap<String , String>>> , aof_file : Arc<Mutex<Aof>>){
    let mut buf = [0u8 ; 4098];
    loop {
        let n = match socket.read(&mut buf).await {
            Ok(0) => return, 
            Ok(n) => n,    
            Err(_) => {
                // println!("failed to read from socket; err = {:?}", e);
                return;
            }
        };

        let raw_data = &buf[0..n];
        let command = parse_string(raw_data);
        match command {
            Command::Get(key) =>{
                let value = {
                    let db_lock = db.lock().unwrap();
                    db_lock.get(&key).cloned()
                };
                match value {
                    Some(val) => {
                        let response = format!("${}\r\n{}\r\n", val.len(), val);
                        socket.write_all(response.as_bytes()).await.unwrap();
                    }
                    None => {
                        socket.write_all(b"$-1\r\n").await.unwrap();
                    }
                }
                
            }
            Command::Set(key , value) => {
                {
                    let mut db_lock = db.lock().unwrap();
                    db_lock.insert(key.clone(), value.clone());
                    
                }
                {
                    let mut aof_lock = aof_file.lock().unwrap();
                    aof_lock.write(key.as_str(), value.as_str()).expect("Failed to write to log");
                }
                socket.write_all(b"+OK\r\n").await.unwrap();
            }
            Command::Ping() => {
                socket.write_all(b"+PONG\r\n").await.unwrap();
            }
            Command::Invalid =>{
                // println!("Command invalid");
                socket.write_all(b"-ERR unknown command\r\n").await.unwrap();
            }
            Command::Commanddocs() =>{
                socket.write_all(b"*0\r\n").await.unwrap();
            }
        }

    }   
}


fn parse_string(buf : &[u8]) -> Command{
    match str::from_utf8(buf) {
        Ok(input)=> {
            let parts : Vec<&str>= input.trim().split("\r\n").collect();
            if parts.len() < 3{
                // println!("1");
                return Command::Invalid
            }
            let command_name = parts[2].to_ascii_uppercase();
            // println!("{command_name}");
            match command_name.as_str(){
                "GET" => {
                    if parts.len() >= 5{
                        let key = parts[4].to_string();
                        return Command::Get(key);
                    }
                    else{
                        return Command::Invalid
                    }
                }
                "PING" => {
                    return Command::Ping();
                }
                "SET" =>{
                    if parts.len() < 7 {
                        return Command::Invalid
                    } 
                    return Command::Set(parts[4].to_string(), parts[6].to_string())
                }
                "COMMAND" =>{
                    return Command::Commanddocs();
                }
                _=> {
                    return Command::Invalid;
                }
            }
        }

        Err(_e)=> {
            return Command::Invalid;
        }
    }

}
