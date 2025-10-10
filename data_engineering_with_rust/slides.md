---
theme: default
paginate: true
---

<!-- _footer: EuroRust 2025 -->

# Data Engineering with Rust

## From 🐼 to 🦀

<!--
Welcome to my talk about data engineering with rust.

- objective

- tools

- data pipelines
-->

---

# whoami

**Michele Vigilante**

[_@vigimite_](https://github.com/vigimite)

- Based in Vienna, Austria
- 8+ years of dev experience
- Programmatic AdTech  
- Maintain a small OSS tool

<!--
- 3 years with DE

- onboarded 2 teams to Rust

- rewrote data pipeline in rust

- Aqueducts
-->

---

# What is data engineering exactly?

<!--
- Q: Who knows what an ETL pipeline is?

- Q: Who has worked with pandas/spark/hadoop etc.?

- explain domain based on a scenario
-->

---

# The scenario

## Meet [quackingawesome.com](https://www.youtube.com/watch?v=dQw4w9WgXcQ) 🦆
*Europe's leading rubber duck marketplace*

<div data-marpit-fragment>

- **750K daily active users**
- **20K daily purchases** (2-3% conversion rate)
- **€37 average order value**
- **50K+ rubber duck varieties (including 🦀 shaped ones)**

</div>

<!--
- demonstrate multistage pipeline ingestion <> reporting

- reasonable numbers for a medium sized ecommerce platform
-->

---

# Not all data is created equal

<div data-marpit-fragment>

### Operational Data
Required for a platform to function
- Shopping cart updates
- Purchase transactions

</div>

<div data-marpit-fragment>

### Analytical Data
Enhances understanding, not required to operate
- Product views
- Browsing behavior

</div>

<!--
- Most companies start by only capturing operational data

- Analytical data is where competitive advantage comes from

- Operational = keeps the lights on

- Analytical = turns the lights into a competitive advantage
-->

---

# Analytical data enables you to ask questions

- Do customers buying rubber ducks also purchase bath-time varieties?
- Which rubber duck categories have the highest cart abandonment?
- What's the customer journey from search to checkout?
- Are users discovering our premium 🦀 rust-themed collection?

<!--
- These questions directly impact revenue
-->

---

<!-- _footer: Source *: [McKinsey & Company, "How retailers can keep up with consumers"](https://www.mckinsey.com/industries/retail/our-insights/how-retailers-can-keep-up-with-consumers#/auth-download/%2F~%2Fmedia%2Fmckinsey%2Findustries%2Fretail%2Four%20insights%2Fhow%20retailers%20can%20keep%20up%20with%20consumers%2Fhow_retailers_can_keep_up_with_consumers_v2.pdf%3FshouldIndex%3Dfalse) -->

# How can we capitalize on analytical data?

_Amazon's recommendation features like "frequently bought together" drive 35% of purchases*_

<div data-marpit-fragment>

### For quackingawesome:

- **Current**: €37 average order
- **With 15% upsell**: €42.50 average order  
- **Daily impact**: +€110K additional revenue
- **Annual impact**: +€40M revenue

</div>

<!--
- scale determines viability

- €40M additional revenue justyfies a large analytics team

- data science, data analytics
-->

---

# The catch with analytical data

**You can't answer questions retroactively without data**

Start collecting now, ask questions later

<!--
- Eventually you will want to be able to answer these questions

- The best time to start collecting was yesterday, second best is today
-->

---

# Capturing User Actions

### Building a reliable, high-performance data ingestion system

<!--
- Transition from "why collect data" to "how to collect data"

- reliability is key -> downstream impact
-->

---

# Data Ingestion Requirements

### Every user action needs to be tracked:
- 🦆 Product views
- 🔍 Search queries
- ⏱️ Time spent on pages

<!--
- capture as many data points as possible

- don't impact UX
-->

---

# Problem 1: Scale

### quackingawesome operational data:

- **20K** transactions × **~1KB** / transaction ≈ **20MB** daily operational data
- **7,3GB** / year

<div data-marpit-fragment>

### Analytical data volume:

- **750K** daily users × **~20** events/user = **15M** events/day
- ~ **200B** per event (timestamp, user_id, event_type, metadata)
- **15M** events/day x **200B** = **≈3GB**
- **≈1TB** / year

</div>

<!--
- tracking every click, search, action and interaction

- 10x-100x scale for analytical data

- don't write this into your DB

- consider streaming architecture
-->

---

# Problem 2: Reliability

_The internet is a messy place_

### What happens to in-flight requests when users:

- Navigate to another page?
- Close the browser tab?
- Lose mobile network connection?

### Lower latency = Higher capture rate

<!--
- don't block UI or at least minimize impact

- browser APIs exist but issues with CORS
-->

---

# Event Ingestion Service

_A lightweight HTTP endpoint that accepts event data from clients_

<div data-marpit-fragment>

### Requirements:

- **Fast response** (<50ms) to prevent event loss
- **Fire-and-forget** - acknowledge immediately, process async
- **Handle high volume** - 15M+ events per day

</div>

<div data-marpit-fragment>

![img](assets/data_ingestion.png)

</div>

<!--
- Industry standard pattern

- browsers send events, we ack and queue

- decoupling ingestion from processing

- message queue provides durability, backpressure and an integration point
-->

---


# Why don't we write to a DB?

### DB write:

- **Connection pooling overhead** - limited connections
- **Transaction overhead** - ACID guarantees we don't need
- **Blocking I/O** - wait for write confirmation

### Via Kafka:

- **Fire-and-forget** - just append to log
- **High throughput** - millions of events/sec

<!--
- DBs optimized for complex queries, not high-volume writes

- append only log

- replayability/reprocessing

- Multiple consumers can process same event stream
-->

---

<!-- _footer: Source *: [Anton Putra - Rust vs C++ Performance: Can Rust Actually Be Faster? (Pt. 2)](https://www.youtube.com/watch?v=5-sDEDBJPlY) -->

# Building the service

- **📦 [axum](https://crates.io/crates/axum)** - Web Framework (or whatever you prefer)
- **📦 [rdkafka](https://crates.io/crates/rdkafka)** - Production-grade Kafka client

```rust
let record = FutureRecord::to("user-events")
    .key(&id)
    .payload(&event);

producer.send(
    record,
    Duration::from_secs(0)  // Don't wait
).await?;
```

### Expected Performance*: **> 50K** requests/sec per core

<!--
- based on librdkafka by confluent

- simple API

- can skip ACK
-->

---

# From Events to Insights

## Storing and processing analytical data

<!--
- Transition from "how to capture events" to "what to do with them"

- up to this point everything was stream-based

- avoid stream-based due to complexity
-->

---

<!-- _footer: 📦 [parquet](https://crates.io/crates/parquet) -->

![bg contain left:20%](assets/parquet_king.png)

# Storing OLAP Data

### CSV

- **Human readable** but inefficient to parse
- **No compression** stores everything in plain text
- **Read entire file** for any query

### Apache Parquet (Columnar)

- **Column compression** - similar values grouped together
- **Column pruning** - only read columns you need
- **Predicate pushdown** - filter before loading into memory
- **90% smaller** than equivalent CSV

<!--
- File based storage

- 3GB Daily events vs ~300MB

- Header/footer with metadata for filtering

- Row groups with meta and statistics (min/max, null counts)

- Query engine can skip entire row groups based on metadata (predicate pushdown)
-->

---

<!-- _footer: Source *: <https://calculator.aws/>\n_(RDS: db.r6g.xlarge, eu-central-1, 1TB General Purpose SSD)_ -->

# Why use Files?

### Data Portability

- **No vendor lock-in** - Parquet is widely supported

### Cost* (1TB/year analytical data):

* **RDS PostgreSQL**: ~$7,000/year
  - after 3 years: ~$10,000/year

* **S3 + Parquet**: ~$0.09/month = ~$1/year
  - after 3 years: ~$10/year

<!--
- switch tools without migrations

- no abstraction layer just directly access storage

- so we read the files, what now?
-->

---

<!-- _footer: 📦 [arrow-rs](https://crates.io/crates/arrow) -->

# Apache Arrow

![bg contain right:40%](assets/rows_vs_cols.png)

- **In-memory columnar format** - efficient data representation
- **Zero-copy reads** - no deserialization overhead
- **Language agnostic** - same format across Python, Rust, C++, Java

<!--
- Arrow is the lingua franca of modern analytics

- Zero-copy, read once

- industry standard

- FlightSQL

- SIMD = Single Instruction Multiple Data - modern CPUs have 256-bit or 512-bit registers

- One value per instruction vs. 8 32-bit integers in one instruction

- Main reason why columnar wins for analytical tasks
-->

---

<!-- _footer: 📦 [arrow-rs](https://crates.io/crates/arrow) -->

```rust
use arrow::array::{Float64Array, Int64Array};
use arrow::compute::kernels::aggregate;

// Create arrays with event data
let cost = Float64Array::from(vec![37.0, 42.5, 15.0, 28.0, 55.0, 12.5]);
let page_view_duration = Int64Array::from(vec![3500, 2100, 4200, 1500, 5800, 800]);

// Fast vectorized operations with SIMD
let total_revenue = aggregate::sum(&cost)?;
let avg_duration = aggregate::mean(&page_view_duration)?;
```

<!--
- RecordBatch is like a DataFrame row group

- All operations are vectorized automatically

- DataFusion and Polars build on this
-->

---

<!-- _footer: 📦 [datafusion](https://crates.io/crates/datafusion) -->

![img w:500](assets/datafusion.png)

- **Query engine** built on Apache Arrow
- **Query different data sources** - Parquet, CSV, JSON from local disk or cloud object stores
- **Very fast** - Competitive performance with [polars](https://pola.rs) and [duckdb](https://duckdb.org/)

<!--
- Andy Grove, Apache Arrow PMC member

- Build your own DB

- Currently primarily maintained by InfluxDB and Andrew Lamb

- Great community

- Many other projects are built on top of DataFusion - it's becoming the de facto SQL engine for Arrow
-->

---

<!-- _footer: 📦 [datafusion](https://crates.io/crates/datafusion)\n📦 [polars](https://crates.io/crates/polars) -->

![bg contain right:30%](assets/query_engines.png)

# What is a Query Engine?

- Takes a declarative query
- Plans execution
- Executes the plan

### Query Engine vs. RDBMS:

- **Query Engine**: query processing core, lightweight and embeddable
- **RDBMS**: Query engine + user management + transactions + durability + ...

<!--
- declarative (what you want) -> imperative execution (how to get it)

- Standalone query engines extract just this core functionality

- don't need traditional database features for analytics
-->

---

<!-- _footer: 📦 [datafusion](https://crates.io/crates/datafusion) -->

```rust
let ctx = SessionContext::new();

// Extract: Read user events from S3
let events = ctx.read_parquet(
    "s3://events/2025-01-01/*.parquet", 
    ParquetReadOptions::default()
).await?;

// Transform: Filter and aggregate
let product_views = events
    .filter(col("event_type").eq(lit("product_view")))?
    .select(vec![col("product_id"), col("user_id")])?
    .aggregate(
        vec![col("product_id")], 
        vec![count(col("user_id")).alias("view_count")]
    )?;

// Load: Write results back to S3
product_views.write_parquet("s3://analytics/daily-views/", None).await?;
```

<!--
- Query to count views per product

- All operations are lazy

- DataFusion optimizes the entire pipeline before execution
-->

---

<!-- _footer: 📦 [datafusion](https://crates.io/crates/datafusion) -->

```rust
let ctx = SessionContext::new();

// Extract: Create `events` table from S3
ctx.register_parquet(
    "events", 
    "s3://events/2025-01-01/*.parquet", 
    ParquetReadOptions::default()
).await?;

// Transform: Filter and aggregate
let product_views = ctx.sql("
    SELECT product_id, COUNT(user_id) as view_count
    FROM events
    WHERE event_type = 'product_view'
    GROUP BY product_id
").await?;

// Load: Write results back to S3
product_views.write_parquet("s3://analytics/daily-views/", None).await?;
```

<!--
- Same query as before

- register_parquet creates a virtual table pointing to S3 files

- Both APIs compile to identical execution plans
-->

---

# The Problem with Raw Parquet Files

### What happens when you need to:

- **Update or delete specific records?** - Parquet files are immutable
- **Handle concurrent writes?** - Multiple processes writing simultaneously
- **Track schema evolution?** - Column additions, type changes over time

---

![bg contain right:32%](assets/lakehouse_formats.png)

# Lakehouse Table Formats

- **Metadata layer** on top of Parquet files in object storage
- **Transaction logs** track all changes and file locations
- **ACID guarantees** without traditional databases

<!--
- Add a meta data layer, like a transaction log

- Defined protocol on how to read and write

- Apache Iceberg - originally by Netflix

- Delta Lake - Databricks' format

- DuckLake - super new from the folks at DuckDB
-->

---

![bg contain](assets/delta_table.png)

---

<!-- _footer: 📦 [delta-rs](https://crates.io/crates/deltalake) -->

![bg contain left:20%](assets/deltars.svg)

# Delta-rs: Delta Lake for Rust

- **Native Rust implementation** of Delta Lake protocol
- **DataFusion integration** - query Delta tables directly
- **Object store support** - works with S3, Azure, GCS, local files

<div data-marpit-fragment>

### Features:

- **ACID transactions** - safe concurrent reads and writes
- **Time travel** - query historical versions of data
- **Schema evolution** - add/remove columns
- **Compaction** - automatic small file optimization
- **Optimize Z Order** - advanced sorting optimization

</div>

<!--
- delta-rs is a complete reimplementation of Delta Lake in Rust

- designed to be embedable

- Time travel!!!

- Schema evolution handles the common case of adding tracking fields over time

- Compaction automatically merges small files to maintain query performance
-->

---

<!-- _footer: 📦 [delta-rs](https://crates.io/crates/deltalake) -->

```rust
// Create or open Delta table
let table = DeltaOps::try_from_uri("s3://analytics/user-events").await?
    .create()
    .with_columns(vec![
        ("user_id", "bigint"),
        ("event_type", "string"), 
        ("timestamp", "timestamp")
    ])
    .await?;

// Write data with ACID guarantees
DeltaOps::from(table)
    .write(events_batch)
    .with_save_mode(SaveMode::Append)
    .await?;

// Query using DataFusion
let ctx = SessionContext::new();
ctx.register_table("events", Arc::new(table))?;

let results = ctx.sql("
    SELECT event_type, COUNT(*) 
    FROM events 
    WHERE timestamp > '2025-01-01'
    GROUP BY event_type
").await?.collect().await?;
```

---

# Bringing It All Together

## Finishing our analytics pipeline

<!--
- We've covered all the individual pieces: ingestion, storage, querying, table management

- Now let's see how they work together to solve our original €40M revenue opportunity

- This section shows a production-ready architecture using the Rust ecosystem
-->

---

<!-- _footer: 📦 [kafka-delta-ingest](https://github.com/delta-io/kafka-delta-ingest) -->

# High level architecture

![img](assets/data_ingestion_complete.png)

- **kafka-delta-ingest**: Continuously writes Kafka data to Delta tables
- **Delta Lake**: ACID storage
- **Analytics Service**: Builds exportable reports using DataFusion

<!--
- Full production grade pipeline

- kafka-delta-ingest is a standalone service, made by databricks

- It handles batching, retries, and schema evolution automatically

- Analytics service is our querying service
-->

---

<!-- _footer: 📦 [datafusion](https://crates.io/crates/datafusion) -->

# The Analytics Service

- **Queries Delta tables** using DataFusion to create intermediate representations of data
- **Orchestrates the queries** by executing via triggers or via schedule
- **Exports reports** for downstream consumers (dashboards, ML models, etc.)

<!--
- can be deployed on lambda or as a full webservice

- Single binary
-->

---

![bg right:40%](assets/rubber_duck.png)

# We can now

- **Answer analytical questions** - frequently bought together, cart abandonment, user journeys
- **Generate reports** - revenue impact, conversion metrics, product performance
- **React programmatically** - update recommendations in real-time based on fresh data

<!--
- This entire stack runs reliably, costs less than traditional solutions, and handles enterprise scale
-->

---

# Tips & tricks

* Think about partitioning from the start
* Use event based triggers instead of scheduling
* Batch processing is much easier than streaming
* Parallelize IO as much as possible
* Split your pipelines up
    - Preaggregate data
    - Medallion architecture

--- 

![bg contain right:50%](assets/qrcode.png)

# Thank You!

**GitHub:** [@vigimite](https://github.com/vigimite)
**Email:** michelevig@protonmail.com
