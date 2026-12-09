use mongodb::{Client, error::Result};
use std::thread;
use std::env;
use dotenvy::dotenv;

use axum::{
    routing::get,
    Router,
};

static ROOT_ADDRESS: &str = "";
static MODEL_INFO_ADDRESS: &str = "";
static RELOAD_MODEL_ADDRESS: &str = "";
static PREDICTIONS_ADDRESS: &str = "";
static LOGS_ADDRESS: &str = "";
static CLEAR_CACHE_ADDRESS: &str = "";
static HEALTH_INFO_ADDRESS: &str = "";
#[tokio::main]
mod OncoMind_Api_Controller
{
    async fn main(){

    }
    async fn ModelInfo -> Result<()>{}
    async fn ReloadModel -> Result<()>{}
    async fn UpdateModel -> Result<()>{}
    async fn Predictions -> Result<()>{}
    async fn Logs -> Result<()>{}
    async fn ClearCache -> Result<()>{}
    async fn Health -> Result<()>{}
    async fn root(){
        println!("System is running!");
    }
}

