use plotlars::{BarPlot, Orientation, Plot, Rgb, Text};
use polars::prelude::*;

pub fn run() {
    println!("Example 1: Annual Revenue Impact from Upselling");
    println!("================================================\n");

    // Simple calculation: 20,700 avg daily sales * 365 days
    let annual_sales = 20_700 * 365;

    // Revenue without upselling (base €37 per order)
    let revenue_without = annual_sales as f32 * 37.0;

    // Revenue with 15% upselling (€42.50 avg order)
    let revenue_with = annual_sales as f32 * 42.50;

    // Create DataFrame with grouping to get different colors
    let plot_df = df![
        "comparison" => &["Revenue", "Revenue"],
        "scenario" => &["With Upselling", "Without Upselling", ],
        "revenue" => &[revenue_with, revenue_without],
    ]
    .expect("Failed to create DataFrame");

    BarPlot::builder()
        .data(&plot_df)
        .labels("comparison")
        .values("revenue")
        .group("scenario")
        .orientation(Orientation::Vertical)
        .colors(vec![
            Rgb(0, 128, 128),   // Teal for with upselling
            Rgb(128, 128, 128), // Gray for without upselling
        ])
        .plot_title(
            Text::from("Annual Revenue Impact: €40M+ Additional Revenue")
                .font("Arial")
                .size(20),
        )
        .x_title(Text::from("").font("Arial").size(15))
        .y_title(Text::from("Annual Revenue (€)").font("Arial").size(15))
        .build()
        .write_image("result1.png", 500, 800, 2.0)
        .unwrap();
}
