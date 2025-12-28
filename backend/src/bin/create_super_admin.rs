//! Script para criar super_admin via console
//!
//! Uso:
//!   cargo run --bin create_super_admin -- --name "Nome" --email "email@example.com" --password "senha123"
//!
//! Ou interativo:
//!   cargo run --bin create_super_admin

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use clap::Parser;
use sqlx::PgPool;
use std::io::{self, Write};
use uuid::Uuid;

#[derive(Parser, Debug)]
#[command(name = "create_super_admin")]
#[command(about = "Cria um super_admin no sistema (apenas via console)")]
struct Args {
    /// Nome do super admin
    #[arg(short, long)]
    name: Option<String>,

    /// Email do super admin
    #[arg(short, long)]
    email: Option<String>,

    /// Senha do super admin
    #[arg(short, long)]
    password: Option<String>,
}

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn read_password(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    rpassword::read_password().unwrap_or_else(|_| {
        // Fallback se rpassword falhar
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim().to_string()
    })
}

fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("Erro ao gerar hash da senha: {}", e))
}

async fn check_email_exists(pool: &PgPool, email: &str) -> Result<bool, sqlx::Error> {
    let result: Option<(i64,)> =
        sqlx::query_as("SELECT 1 FROM users WHERE email = $1 AND role = 'super_admin'")
            .bind(email)
            .fetch_optional(pool)
            .await?;

    Ok(result.is_some())
}

async fn create_super_admin(
    pool: &PgPool,
    name: &str,
    email: &str,
    password_hash: &str,
) -> Result<Uuid, sqlx::Error> {
    let (id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO users (name, email, password_hash, role, is_active)
        VALUES ($1, $2, $3, 'super_admin', true)
        RETURNING id
        "#,
    )
    .bind(name)
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await?;

    Ok(id)
}

#[tokio::main]
async fn main() {
    println!("==========================================");
    println!("  Menu Digital - Criar Super Admin");
    println!("==========================================\n");

    // Parse argumentos
    let args = Args::parse();

    // Obter dados (args ou interativo)
    let name = args.name.unwrap_or_else(|| read_input("Nome: "));
    let email = args.email.unwrap_or_else(|| read_input("Email: "));
    let password = args.password.unwrap_or_else(|| read_password("Senha: "));

    // Validacoes basicas
    if name.trim().is_empty() {
        eprintln!("\nErro: Nome nao pode ser vazio");
        std::process::exit(1);
    }

    if email.trim().is_empty() || !email.contains('@') {
        eprintln!("\nErro: Email invalido");
        std::process::exit(1);
    }

    if password.len() < 8 {
        eprintln!("\nErro: Senha deve ter no minimo 8 caracteres");
        std::process::exit(1);
    }

    // Conectar ao banco
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        eprintln!("\nErro: DATABASE_URL nao definida");
        eprintln!("Defina a variavel de ambiente ou crie um arquivo .env");
        std::process::exit(1);
    });

    println!("\nConectando ao banco de dados...");

    let pool = PgPool::connect(&database_url).await.unwrap_or_else(|e| {
        eprintln!("\nErro ao conectar ao banco: {}", e);
        std::process::exit(1);
    });

    // Verificar se email ja existe
    match check_email_exists(&pool, &email).await {
        Ok(true) => {
            eprintln!("\nErro: Ja existe um super_admin com este email");
            std::process::exit(1);
        }
        Ok(false) => {}
        Err(e) => {
            eprintln!("\nErro ao verificar email: {}", e);
            std::process::exit(1);
        }
    }

    // Hash da senha
    println!("Gerando hash da senha...");
    let password_hash = hash_password(&password).unwrap_or_else(|e| {
        eprintln!("\nErro: {}", e);
        std::process::exit(1);
    });

    // Criar super admin
    println!("Criando super_admin...");
    match create_super_admin(&pool, &name, &email, &password_hash).await {
        Ok(id) => {
            println!("\n==========================================");
            println!("  Super Admin criado com sucesso!");
            println!("==========================================");
            println!("  ID:    {}", id);
            println!("  Nome:  {}", name);
            println!("  Email: {}", email);
            println!("  Role:  super_admin");
            println!("==========================================\n");
        }
        Err(e) => {
            eprintln!("\nErro ao criar super_admin: {}", e);
            std::process::exit(1);
        }
    }
}
