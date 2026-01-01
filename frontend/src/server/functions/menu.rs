//! Menu Server Functions
//!
//! Server functions for fetching menu data (public cardápio).
//! These are used for SSR on public menu pages.

use dioxus::prelude::*;
use menudigital_shared::{CategoryResponse, MenuItemResponse, TagResponse, TenantPublicResponse};

/// Get tenant by slug (public)
#[server(GetTenantBySlug)]
pub async fn get_tenant_by_slug(slug: String) -> Result<TenantPublicResponse, ServerFnError> {
    // TODO: Replace with real database query
    // For now, return mock data for development

    if slug == "demo-restaurant" || slug == "restaurante-demo" {
        Ok(TenantPublicResponse {
            id: "tenant-001".to_string(),
            slug: slug.clone(),
            name: "Restaurante Demo".to_string(),
            business_type: "restaurant".to_string(),
            logo_url: Some("/images/logo-demo.png".to_string()),
            default_language: "pt".to_string(),
            theme: None,
        })
    } else {
        Err(ServerFnError::new("Restaurante não encontrado"))
    }
}

/// Get all categories for a tenant (public)
#[server(GetPublicCategories)]
pub async fn get_public_categories(
    tenant_slug: String,
    lang: Option<String>,
) -> Result<Vec<CategoryResponse>, ServerFnError> {
    // TODO: Replace with real database query
    let _lang = lang.unwrap_or_else(|| "pt".to_string());

    if tenant_slug != "demo-restaurant" && tenant_slug != "restaurante-demo" {
        return Err(ServerFnError::new("Restaurante não encontrado"));
    }

    // Mock categories
    Ok(vec![
        CategoryResponse {
            id: "cat-001".to_string(),
            parent_category_id: None,
            name: "Entradas".to_string(),
            name_pt: "Entradas".to_string(),
            name_en: Some("Starters".to_string()),
            description: Some("Deliciosas opções para começar".to_string()),
            description_pt: Some("Deliciosas opções para começar".to_string()),
            description_en: Some("Delicious options to start".to_string()),
            image_url: None,
            display_order: 1,
            is_active: true,
            item_count: 4,
            created_at: None,
            updated_at: None,
        },
        CategoryResponse {
            id: "cat-002".to_string(),
            parent_category_id: None,
            name: "Pratos Principais".to_string(),
            name_pt: "Pratos Principais".to_string(),
            name_en: Some("Main Courses".to_string()),
            description: Some("Nossos pratos especiais".to_string()),
            description_pt: Some("Nossos pratos especiais".to_string()),
            description_en: Some("Our special dishes".to_string()),
            image_url: None,
            display_order: 2,
            is_active: true,
            item_count: 6,
            created_at: None,
            updated_at: None,
        },
        CategoryResponse {
            id: "cat-003".to_string(),
            parent_category_id: None,
            name: "Bebidas".to_string(),
            name_pt: "Bebidas".to_string(),
            name_en: Some("Drinks".to_string()),
            description: Some("Refrescantes e saborosas".to_string()),
            description_pt: Some("Refrescantes e saborosas".to_string()),
            description_en: Some("Refreshing and tasty".to_string()),
            image_url: None,
            display_order: 3,
            is_active: true,
            item_count: 8,
            created_at: None,
            updated_at: None,
        },
        CategoryResponse {
            id: "cat-004".to_string(),
            parent_category_id: None,
            name: "Sobremesas".to_string(),
            name_pt: "Sobremesas".to_string(),
            name_en: Some("Desserts".to_string()),
            description: Some("Doces irresistíveis".to_string()),
            description_pt: Some("Doces irresistíveis".to_string()),
            description_en: Some("Irresistible sweets".to_string()),
            image_url: None,
            display_order: 4,
            is_active: true,
            item_count: 5,
            created_at: None,
            updated_at: None,
        },
    ])
}

/// Get menu items for a tenant (public)
#[server(GetPublicMenuItems)]
pub async fn get_public_menu_items(
    tenant_slug: String,
    category_id: Option<String>,
    lang: Option<String>,
    featured_only: Option<bool>,
) -> Result<Vec<MenuItemResponse>, ServerFnError> {
    use rust_decimal_macros::dec;

    let _lang = lang.unwrap_or_else(|| "pt".to_string());
    let _featured_only = featured_only.unwrap_or(false);

    if tenant_slug != "demo-restaurant" && tenant_slug != "restaurante-demo" {
        return Err(ServerFnError::new("Restaurante não encontrado"));
    }

    // Mock menu items
    let all_items = vec![
        // Entradas
        MenuItemResponse {
            id: "item-001".to_string(),
            category_id: "cat-001".to_string(),
            internal_code: Some("ENT001".to_string()),
            name: "Bolinho de Bacalhau".to_string(),
            name_pt: "Bolinho de Bacalhau".to_string(),
            name_en: Some("Codfish Cakes".to_string()),
            description: Some("6 unidades de bolinho de bacalhau crocante".to_string()),
            description_pt: Some("6 unidades de bolinho de bacalhau crocante".to_string()),
            description_en: Some("6 crispy codfish cakes".to_string()),
            short_description: Some("Crocante e saboroso".to_string()),
            short_description_pt: Some("Crocante e saboroso".to_string()),
            short_description_en: Some("Crispy and tasty".to_string()),
            price: dec!(32.90),
            promotional_price: None,
            effective_price: dec!(32.90),
            is_on_sale: false,
            image_url: Some("/images/menu/bolinho-bacalhau.jpg".to_string()),
            prep_time_minutes: Some(15),
            calories: Some(320),
            allergens: vec!["peixe".to_string(), "glúten".to_string()],
            is_featured: true,
            is_available: true,
            display_order: 1,
            destination: "kitchen".to_string(),
            tags: vec![
                TagResponse { id: "tag-1".to_string(), name: "Popular".to_string(), color: Some("#FF6B6B".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
        MenuItemResponse {
            id: "item-002".to_string(),
            category_id: "cat-001".to_string(),
            internal_code: Some("ENT002".to_string()),
            name: "Carpaccio de Carne".to_string(),
            name_pt: "Carpaccio de Carne".to_string(),
            name_en: Some("Beef Carpaccio".to_string()),
            description: Some("Finas fatias de filé mignon com rúcula e parmesão".to_string()),
            description_pt: Some("Finas fatias de filé mignon com rúcula e parmesão".to_string()),
            description_en: Some("Thin slices of beef tenderloin with arugula and parmesan".to_string()),
            short_description: Some("Clássico italiano".to_string()),
            short_description_pt: Some("Clássico italiano".to_string()),
            short_description_en: Some("Italian classic".to_string()),
            price: dec!(45.00),
            promotional_price: Some(dec!(38.00)),
            effective_price: dec!(38.00),
            is_on_sale: true,
            image_url: Some("/images/menu/carpaccio.jpg".to_string()),
            prep_time_minutes: Some(10),
            calories: Some(280),
            allergens: vec!["lactose".to_string()],
            is_featured: false,
            is_available: true,
            display_order: 2,
            destination: "kitchen".to_string(),
            tags: vec![
                TagResponse { id: "tag-2".to_string(), name: "Promoção".to_string(), color: Some("#4ECDC4".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
        // Pratos Principais
        MenuItemResponse {
            id: "item-003".to_string(),
            category_id: "cat-002".to_string(),
            internal_code: Some("PRI001".to_string()),
            name: "Filé Mignon ao Molho Madeira".to_string(),
            name_pt: "Filé Mignon ao Molho Madeira".to_string(),
            name_en: Some("Beef Tenderloin with Madeira Sauce".to_string()),
            description: Some("Filé mignon grelhado com molho madeira, arroz e batatas rústicas".to_string()),
            description_pt: Some("Filé mignon grelhado com molho madeira, arroz e batatas rústicas".to_string()),
            description_en: Some("Grilled beef tenderloin with Madeira sauce, rice and rustic potatoes".to_string()),
            short_description: Some("Nosso carro-chefe".to_string()),
            short_description_pt: Some("Nosso carro-chefe".to_string()),
            short_description_en: Some("Our signature dish".to_string()),
            price: dec!(89.90),
            promotional_price: None,
            effective_price: dec!(89.90),
            is_on_sale: false,
            image_url: Some("/images/menu/file-mignon.jpg".to_string()),
            prep_time_minutes: Some(25),
            calories: Some(650),
            allergens: vec![],
            is_featured: true,
            is_available: true,
            display_order: 1,
            destination: "kitchen".to_string(),
            tags: vec![
                TagResponse { id: "tag-1".to_string(), name: "Popular".to_string(), color: Some("#FF6B6B".to_string()) },
                TagResponse { id: "tag-3".to_string(), name: "Chef".to_string(), color: Some("#FFE66D".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
        MenuItemResponse {
            id: "item-004".to_string(),
            category_id: "cat-002".to_string(),
            internal_code: Some("PRI002".to_string()),
            name: "Salmão Grelhado".to_string(),
            name_pt: "Salmão Grelhado".to_string(),
            name_en: Some("Grilled Salmon".to_string()),
            description: Some("Filé de salmão grelhado com legumes salteados e purê de batata".to_string()),
            description_pt: Some("Filé de salmão grelhado com legumes salteados e purê de batata".to_string()),
            description_en: Some("Grilled salmon fillet with sautéed vegetables and mashed potatoes".to_string()),
            short_description: Some("Leve e saudável".to_string()),
            short_description_pt: Some("Leve e saudável".to_string()),
            short_description_en: Some("Light and healthy".to_string()),
            price: dec!(79.90),
            promotional_price: None,
            effective_price: dec!(79.90),
            is_on_sale: false,
            image_url: Some("/images/menu/salmao.jpg".to_string()),
            prep_time_minutes: Some(20),
            calories: Some(450),
            allergens: vec!["peixe".to_string()],
            is_featured: true,
            is_available: true,
            display_order: 2,
            destination: "kitchen".to_string(),
            tags: vec![
                TagResponse { id: "tag-4".to_string(), name: "Saudável".to_string(), color: Some("#95E1D3".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
        // Bebidas
        MenuItemResponse {
            id: "item-005".to_string(),
            category_id: "cat-003".to_string(),
            internal_code: Some("BEB001".to_string()),
            name: "Caipirinha".to_string(),
            name_pt: "Caipirinha".to_string(),
            name_en: Some("Caipirinha".to_string()),
            description: Some("Tradicional caipirinha de limão com cachaça artesanal".to_string()),
            description_pt: Some("Tradicional caipirinha de limão com cachaça artesanal".to_string()),
            description_en: Some("Traditional lime caipirinha with artisanal cachaça".to_string()),
            short_description: Some("Clássico brasileiro".to_string()),
            short_description_pt: Some("Clássico brasileiro".to_string()),
            short_description_en: Some("Brazilian classic".to_string()),
            price: dec!(22.00),
            promotional_price: None,
            effective_price: dec!(22.00),
            is_on_sale: false,
            image_url: Some("/images/menu/caipirinha.jpg".to_string()),
            prep_time_minutes: Some(5),
            calories: Some(180),
            allergens: vec![],
            is_featured: true,
            is_available: true,
            display_order: 1,
            destination: "bar".to_string(),
            tags: vec![
                TagResponse { id: "tag-5".to_string(), name: "Alcoólico".to_string(), color: Some("#DDA0DD".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
        MenuItemResponse {
            id: "item-006".to_string(),
            category_id: "cat-003".to_string(),
            internal_code: Some("BEB002".to_string()),
            name: "Suco Natural de Laranja".to_string(),
            name_pt: "Suco Natural de Laranja".to_string(),
            name_en: Some("Fresh Orange Juice".to_string()),
            description: Some("Suco de laranja espremido na hora (400ml)".to_string()),
            description_pt: Some("Suco de laranja espremido na hora (400ml)".to_string()),
            description_en: Some("Freshly squeezed orange juice (400ml)".to_string()),
            short_description: Some("Feito na hora".to_string()),
            short_description_pt: Some("Feito na hora".to_string()),
            short_description_en: Some("Made fresh".to_string()),
            price: dec!(14.00),
            promotional_price: None,
            effective_price: dec!(14.00),
            is_on_sale: false,
            image_url: Some("/images/menu/suco-laranja.jpg".to_string()),
            prep_time_minutes: Some(3),
            calories: Some(120),
            allergens: vec![],
            is_featured: false,
            is_available: true,
            display_order: 2,
            destination: "bar".to_string(),
            tags: vec![
                TagResponse { id: "tag-4".to_string(), name: "Saudável".to_string(), color: Some("#95E1D3".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
        // Sobremesas
        MenuItemResponse {
            id: "item-007".to_string(),
            category_id: "cat-004".to_string(),
            internal_code: Some("SOB001".to_string()),
            name: "Petit Gateau".to_string(),
            name_pt: "Petit Gateau".to_string(),
            name_en: Some("Molten Chocolate Cake".to_string()),
            description: Some("Bolo de chocolate com interior cremoso, servido com sorvete de creme".to_string()),
            description_pt: Some("Bolo de chocolate com interior cremoso, servido com sorvete de creme".to_string()),
            description_en: Some("Chocolate cake with creamy interior, served with vanilla ice cream".to_string()),
            short_description: Some("Irresistível".to_string()),
            short_description_pt: Some("Irresistível".to_string()),
            short_description_en: Some("Irresistible".to_string()),
            price: dec!(28.00),
            promotional_price: None,
            effective_price: dec!(28.00),
            is_on_sale: false,
            image_url: Some("/images/menu/petit-gateau.jpg".to_string()),
            prep_time_minutes: Some(12),
            calories: Some(450),
            allergens: vec!["glúten".to_string(), "lactose".to_string(), "ovos".to_string()],
            is_featured: true,
            is_available: true,
            display_order: 1,
            destination: "kitchen".to_string(),
            tags: vec![
                TagResponse { id: "tag-1".to_string(), name: "Popular".to_string(), color: Some("#FF6B6B".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
        MenuItemResponse {
            id: "item-008".to_string(),
            category_id: "cat-004".to_string(),
            internal_code: Some("SOB002".to_string()),
            name: "Pudim de Leite".to_string(),
            name_pt: "Pudim de Leite".to_string(),
            name_en: Some("Milk Pudding".to_string()),
            description: Some("Tradicional pudim de leite condensado com calda de caramelo".to_string()),
            description_pt: Some("Tradicional pudim de leite condensado com calda de caramelo".to_string()),
            description_en: Some("Traditional condensed milk pudding with caramel sauce".to_string()),
            short_description: Some("Receita da vovó".to_string()),
            short_description_pt: Some("Receita da vovó".to_string()),
            short_description_en: Some("Grandma's recipe".to_string()),
            price: dec!(18.00),
            promotional_price: Some(dec!(15.00)),
            effective_price: dec!(15.00),
            is_on_sale: true,
            image_url: Some("/images/menu/pudim.jpg".to_string()),
            prep_time_minutes: Some(5),
            calories: Some(320),
            allergens: vec!["lactose".to_string(), "ovos".to_string()],
            is_featured: false,
            is_available: true,
            display_order: 2,
            destination: "kitchen".to_string(),
            tags: vec![
                TagResponse { id: "tag-2".to_string(), name: "Promoção".to_string(), color: Some("#4ECDC4".to_string()) }
            ],
            created_at: None,
            updated_at: None,
        },
    ];

    // Filter by category if specified
    let filtered: Vec<MenuItemResponse> = if let Some(cat_id) = category_id {
        all_items.into_iter()
            .filter(|item| item.category_id == cat_id)
            .collect()
    } else {
        all_items
    };

    // Filter featured only if specified
    let result: Vec<MenuItemResponse> = if _featured_only {
        filtered.into_iter()
            .filter(|item| item.is_featured)
            .collect()
    } else {
        filtered
    };

    Ok(result)
}

/// Get a single menu item by ID (public)
#[server(GetPublicMenuItem)]
pub async fn get_public_menu_item(
    tenant_slug: String,
    item_id: String,
    lang: Option<String>,
) -> Result<MenuItemResponse, ServerFnError> {
    // Get all items and find the one we want
    let items = get_public_menu_items(tenant_slug, None, lang, None).await?;

    items.into_iter()
        .find(|item| item.id == item_id)
        .ok_or_else(|| ServerFnError::new("Item não encontrado"))
}

/// Search menu items (public)
#[server(SearchPublicMenuItems)]
pub async fn search_public_menu_items(
    tenant_slug: String,
    query: String,
    lang: Option<String>,
) -> Result<Vec<MenuItemResponse>, ServerFnError> {
    let items = get_public_menu_items(tenant_slug, None, lang, None).await?;
    let query_lower = query.to_lowercase();

    let results: Vec<MenuItemResponse> = items.into_iter()
        .filter(|item| {
            item.name.to_lowercase().contains(&query_lower) ||
            item.description.as_ref().map(|d| d.to_lowercase().contains(&query_lower)).unwrap_or(false) ||
            item.tags.iter().any(|t| t.name.to_lowercase().contains(&query_lower))
        })
        .collect();

    Ok(results)
}
