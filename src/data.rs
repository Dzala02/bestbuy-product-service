use crate::model::Product;
use crate::configuration::Settings;

// Best Buy prototype catalog: 10 sample electronics products (generic, non-branded names).
pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "UltraBook 15 Laptop".to_string(),
            price: 1199.99,
            description: "A thin 15-inch laptop with a 12-core processor, 16 GB RAM and a 1 TB SSD. Built for school, work and light content creation, with all-day battery life.".to_string(),
            image: "/products/laptop.svg".to_string()
        },
        Product {
            id: 2,
            name: "VividView 55-inch 4K Smart TV".to_string(),
            price: 799.99,
            description: "A 55-inch 4K UHD smart TV with HDR10 and built-in streaming apps. Three HDMI ports make it easy to connect a console, soundbar and streaming stick.".to_string(),
            image: "/products/tv.svg".to_string()
        },
        Product {
            id: 3,
            name: "QuietPro Wireless Headphones".to_string(),
            price: 349.99,
            description: "Over-ear Bluetooth headphones with active noise cancelling, 30-hour battery life and a fold-flat design for travel.".to_string(),
            image: "/products/headphones.svg".to_string()
        },
        Product {
            id: 4,
            name: "Nova X Smartphone 256 GB".to_string(),
            price: 999.99,
            description: "An unlocked 6.5-inch smartphone with a triple-lens camera, 256 GB of storage and fast wireless charging.".to_string(),
            image: "/products/phone.svg".to_string()
        },
        Product {
            id: 5,
            name: "SlateTab 11 Tablet".to_string(),
            price: 549.99,
            description: "An 11-inch tablet with a sharp 2K display, stylus support and 128 GB of storage. Great for note-taking, streaming and reading.".to_string(),
            image: "/products/tablet.svg".to_string()
        },
        Product {
            id: 6,
            name: "PulseFit Smartwatch".to_string(),
            price: 329.99,
            description: "A fitness smartwatch with heart-rate and sleep tracking, GPS and up to seven days of battery life.".to_string(),
            image: "/products/watch.svg".to_string()
        },
        Product {
            id: 7,
            name: "PlayCore Gaming Console".to_string(),
            price: 649.99,
            description: "A next-generation gaming console with 1 TB of storage, 4K gaming at up to 120 FPS and a wireless controller.".to_string(),
            image: "/products/console.svg".to_string()
        },
        Product {
            id: 8,
            name: "BoomCube Bluetooth Speaker".to_string(),
            price: 129.99,
            description: "A waterproof portable speaker with deep bass, 20 hours of playtime and stereo pairing.".to_string(),
            image: "/products/speaker.svg".to_string()
        },
        Product {
            id: 9,
            name: "ClearSight 27-inch QHD Monitor".to_string(),
            price: 299.99,
            description: "A 27-inch 1440p IPS monitor with a 165 Hz refresh rate, USB-C input and a height-adjustable stand.".to_string(),
            image: "/products/monitor.svg".to_string()
        },
        Product {
            id: 10,
            name: "PowerDock 65W USB-C Charger".to_string(),
            price: 49.99,
            description: "A compact 65 W GaN charger with two USB-C ports and one USB-A port. Charges a laptop and a phone at the same time.".to_string(),
            image: "/products/charger.svg".to_string()
        },
    ]
}
