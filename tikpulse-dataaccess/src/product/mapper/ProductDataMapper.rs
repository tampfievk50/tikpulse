use tikpulse_domain::dto::Product::Product;
use tikpulse_domain::dto::Shop::Shop;

use crate::product::entity::ProductEntity;
use crate::product::entity::ShopEntity;

pub struct ProductDataMapper;

impl ProductDataMapper {
    pub fn shop_to_domain(m: &ShopEntity::Model) -> Shop {
        Shop {
            id: m.id,
            platform: m.platform.clone(),
            region: m.region.clone(),
            external_id: m.external_id.clone(),
            name: m.name.clone(),
            rating: m.rating,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }

    pub fn product_to_domain(m: &ProductEntity::Model) -> Product {
        Product {
            id: m.id,
            shop_id: m.shop_id,
            platform: m.platform.clone(),
            region: m.region.clone(),
            external_id: m.external_id.clone(),
            title: m.title.clone(),
            category_path: m.category_path.clone(),
            image_url: m.image_url.clone(),
            product_url: m.product_url.clone(),
            status: m.status.clone(),
            first_seen_at: m.first_seen_at,
            created_at: m.created_at,
            updated_at: m.updated_at,
        }
    }
}
