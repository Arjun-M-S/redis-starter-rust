use mini_redis::{client,Result};


#[tokio::main]

async fn main()-> Result<()>{
    let mut _client = client::connect("127.0.0.1:6379").await?;

    // client.set("hello" , "world".into()).await?;

    // let result = client.get("hello").await?;

    // match result {
    //     Some(result) => {
    //         println!("got value from the server; result={:?}", result);
    //     }

    //     None => {
    //         println!("could not get valye from the server");
    //     }
    // };

    Ok(())
}
