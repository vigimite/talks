---
theme: default
paginate: true
---

<!-- _footer: EuroRust 2025 -->

# Data Engineering with Rust

## From 🐼 to 🦀

**Michele Vigilante**

---

# whoami

**Michele Vigilante**

[_@vigimite_](https://github.com/vigimite)

- 8+ years of dev experience
- Programmatic AdTech  
- Maintain a small OSS tool

<!--
- 8 years split: 3 years webdev with functional Scala, 3 most recent years data + web engineering with Rust
- Successfully taught and onboarded 2 teams to Rust
- Programmatic AdTech = HR space, promoting jobs on job boards
- Team completely overhauled data pipeline using Rust → significant business outcomes (detail later)
- Maintain OSS tool/library we use internally
-->

---

# What is data engineering exactly?

<!--
- Ask audience: Who knows what an ETL pipeline is?
- Ask audience: Who has worked with pandas/spark/hadoop etc.?
-->

---

# The scenario

## Meet [quackingawesome.com](https://www.youtube.com/watch?v=dQw4w9WgXcQ) 🦆
*Europe's leading debugging companion marketplace*

<div data-marpit-fragment>

- **750K daily active users**
- **20K daily purchases** (2-3% conversion rate)
- **€37 average order value**
- **50K+ rubber duck varieties (including 🦀 shaped ones)**

</div>

<!--
- Example to demonstrate a multistage data pipeline from ingestion all the way over to reporting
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

* Do customers buying debugging ducks also purchase bath-time varieties?
* Which rubber duck categories have the highest cart abandonment?
* What's the customer journey from search to checkout?
* Are users discovering our premium 🦀 rust-themed collection?

<!--
- These questions directly impact revenue
-->

---

<!-- _footer: Source *: [McKinsey & Company, "How retailers can keep up with consumers"](https://www.mckinsey.com/industries/retail/our-insights/how-retailers-can-keep-up-with-consumers#/auth-download/%2F~%2Fmedia%2Fmckinsey%2Findustries%2Fretail%2Four%20insights%2Fhow%20retailers%20can%20keep%20up%20with%20consumers%2Fhow_retailers_can_keep_up_with_consumers_v2.pdf%3FshouldIndex%3Dfalse)\n📦 [plotlars](https://crates.io/crates/plotlars) -->

# How can we capitalize on analytical data?

<div data-marpit-fragment>

_Amazon's recommendation features like "frequently bought together" drive 35% of revenue*_

</div>
<div data-marpit-fragment>

### For QuackingAwesome:
- **Current**: €37 average order
- **With 15% upsell**: €42.50 average order  
- **Daily impact**: +€110K additional revenue
- **Annual impact**: +€40M revenue

![bg right:38%](./examples/result1.png)

</div>

<!--
- Your scale has to be large enough to justify this
- Even small percentage improvements have huge impact at this volume
- 20K daily sales × €5.50 additional revenue per order = significant business impact
- This assumes modest 15% upsell rate on €37 average order
-->

---

# The catch with analytical data

**You can't answer questions retroactively without data**

Start collecting now, ask questions later

<!--
- You WILL want to ask these questions in 6 months
- The best time to start collecting was yesterday, second best is today
- Forward-thinking companies instrument first, analyze later
-->

---

# Capturing User Actions

### Building a reliable, high-performance data ingestion system

<!--
- Transition from "why collect data" to "how to collect data"
- This part is one of the most important as it has the largest downstream effects
-->

---

# The Data Ingestion Challenge

<div data-marpit-fragment>

### Every user action needs to be tracked:
- 🦆 Product views
- 🔍 Search queries
- ⏱️ Time spent on pages

</div>

<div data-marpit-fragment>

### But browsers are hostile environments:
- Users navigate away quickly
- Mobile networks are unreliable

</div>

<!--
- Set up the problem: We need to capture every user interaction to get our €40M revenue lift
- Browser environment is fundamentally unreliable for data collection
- This leads to the latency requirement - we need to capture events before users disappear
-->

---

# The Data Scale Problem

<div data-marpit-fragment>

### quackingawesome operational data:

- **20K** transactions × **~1KB** / transaction ≈ **20MB** daily operational data
- **7,3GB** / year

</div>

<div data-marpit-fragment>

### Analytical data volume:

- Every click, page navigation, search
- **750K** daily users × **~20** events/user = **15M** events/day
- ~ **200B** per event (timestamp, user_id, event_type, metadata)
- **≈3GB** daily analytical data
- **≈1TB** / year

</div>

<!--
- Analytical events vastly outnumber operational events
- Different order of magnitude: 20K vs millions
- Traditional RDBMS optimized for complex queries, not high-volume writes
- Sets up why we need event streaming architecture
-->

---

# The Reliability Problem

<div data-marpit-fragment>

### What happens to in-flight requests when users:

- Navigate to another page?
- Close the browser tab?
- Lose mobile network connection?

</div>

<div data-marpit-fragment>

### Lower latency = Higher capture rate

</div>

<!--
- Your hypothesis about latency and event capture
- Browser connection abortion on page unload/navigation
- Mobile network issues compound the problem  
- Fast response = events captured before users disappear
- Connect back to business impact: lost events = lost optimization opportunities
- Many implementations block the UI because they're not properly async
- Slow tracking calls directly impact user experience and conversion rates
-->

---

# Our Event Tracking Service

<div data-marpit-fragment>

### What we need to build:
A lightweight HTTP endpoint that accepts event data from browsers

</div>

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
- Simple concept: browsers send events, we acknowledge and queue them
- Decoupling ingestion from processing is key to reducing latency
- Message queue provides durability and backpressure
- This pattern is used by most analytics providers
-->

---


# Why Kafka instead of direct DB writes?

<div data-marpit-fragment>

### Direct to Database:

- **Connection pooling overhead** - limited connections
- **Transaction overhead** - ACID guarantees we don't need
- **Blocking I/O** - wait for write confirmation
- **~100-500ms latency** ❌

</div>

<div data-marpit-fragment>

### Via Kafka:

- **Fire-and-forget** - just append to log
- **Built for high throughput** - millions of events/sec
- **~5-10ms latency** ✅

</div>

<!--
- DBs optimized for complex queries, not high-volume writes
- Kafka is just an append-only log - extremely fast
- Can replay events if processing fails
- Multiple consumers can process same event stream
- This is why every major analytics platform uses message queues
-->

---

<!-- _footer: Source *: [Anton Putra - Rust vs C++ Performance: Can Rust Actually Be Faster? (Pt. 2)](https://www.youtube.com/watch?v=5-sDEDBJPlY) -->

# Crates

- **📦 [axum](https://crates.io/crates/axum)** - Web Framework (or whatever you prefer)
- **📦 [rdkafka](https://crates.io/crates/rdkafka)** - Production-grade Kafka client (Rust bindings to librdkafka)

### Expected Performance*: **> 50K** requests/sec per core

```rust
let record = FutureRecord::to("user-events")
    .key(&id)
    .payload(&event);

producer.send(
    record,
    Duration::from_secs(0)  // Don't wait
).await?;
```

<!--
- FutureRecord provides fluent API for building Kafka messages
- Duration::from_secs(0) means truly fire-and-forget
- Processing happens completely separately from HTTP response
- Can handle 280x our average load during peak traffic
-->

---

# From Events to Insights

## Storing and processing analytical data

<!--
- Transition from "how to capture events" to "what to do with them"
- Events in Kafka are just the beginning - need to make them queryable
- This is where the real data engineering challenges begin
-->

---

# The Big Data Era vs Today

![bg contain right:40%](assets/big_data.jpg)

<div data-marpit-fragment>

### 2010s: The Distributed Era

- **Data > Available RAM** ➡️ Hadoop clusters required
- **"Big Data"** = Spark, distributed everything

</div>

<div data-marpit-fragment>

### 2020s: Single node compute

- **Modern laptops**: 32-64GB RAM standard
- **Fast NVMe SSDs** (7GB/s read speeds)  
- **"Medium data"**

</div>

<!--
- 2000s: Hadoop (HDFS + MapReduce) for data > RAM, very slow disk-based processing
- 2010s: Spark improved speed with in-memory processing, but still needed clusters
- Both were responses to "data larger than available RAM" constraint
- Moore's Law continued: RAM became cheaper, CPUs got more cores, storage got faster
- Single powerful machine often outperforms small cluster (no network overhead)
-->

---

# OLTP vs. OLAP

<div data-marpit-fragment>

### Online Transaction Processing (Operational Data)
- **Row-based storage** - optimized for reading/writing individual records
- **ACID transactions** - consistency is critical
- **Point queries** - "Get order #12345"

</div>

<div data-marpit-fragment>

### Online Analytical Processing (Analytical Data) 
- **Column-based storage** - optimized for scanning large datasets
- **Eventual consistency** - speed over perfect consistency
- **Aggregate queries** - "Count all views by product category"

</div>

<!--
- Our 15M daily events need OLAP-style processing
- This is why we can't just "write events to the database" efficiently
-->

---

# How to Store OLAP Data

<div data-marpit-fragment>

### CSV (Row-based)

- **Human readable** but inefficient to parse
- **No compression** stores everything in plain text
- **Read entire file** for any query

</div>

<div data-marpit-fragment>

![bg contain left:20%](assets/parquet_king.png)

### Apache Parquet (Columnar)

- **Compressed columns** - similar values grouped together
- **Column pruning** - only read columns you need
- **Predicate pushdown** - filter before loading into memory
- **90% smaller** than equivalent CSV

</div>

<!--
- CSV: 3GB daily events = 3GB to store, must read all for any query
- Parquet: 3GB daily events = ~300MB to store, can read just needed columns
- For "count views by product", Parquet reads 2 columns vs entire CSV
- Parquet structure: Header/footer with metadata for filtering, data stored in row groups
- Each row group has metadata and statistics (min/max values, null counts)
- Query engine can skip entire row groups based on metadata (predicate pushdown)
- Sets up why we need Rust parquet readers/writers for performance
-->

---

<!-- _footer: Source *: <https://calculator.aws/>\n_(RDS: db.r6g.xlarge, eu-central-1, 1TB General Purpose SSD)_ -->

# Why Files Instead of Database?

<div data-marpit-fragment>

### Data Portability

- **No vendor lock-in** - Parquet files work everywhere
- **Cross-language support** - many languages have Parquet reader/writer implementations

</div>

<div data-marpit-fragment>

### Cost* (1TB/year analytical data):

- **RDS PostgreSQL**: ~$7,000/year
  - after 3 years: ~$10,000/year
- **S3 + Parquet**: ~$0.09/month = ~$1/year
  - after 3 years: ~$10/year

</div>

<!--
- Database storage is expensive and optimized for OLTP workloads
- File-based approach allows you to use cheaper object storage (S3)
- Data portability means you can switch tools without data migration
- Files can be processed by multiple systems simultaneously
- For analytical workloads, files often perform better than databases anyway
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
- Zero-copy means you can read data once and pass references around
- All major analytics tools now use Arrow as their internal format
- This is what makes cross-language interoperability possible
-->

---

<!-- _footer: 📦 [arrow-rs](https://crates.io/crates/arrow) -->

# Arrow Architecture: Data + Compute

<div data-marpit-fragment>

### Core Components:

- **Data structures** - Arrays, RecordBatches, Schemas
- **Compute kernels** - Vectorized operations (filter, aggregate, join)
- **Modular design** - Mix and match operations as needed

</div>

<div data-marpit-fragment>

### SIMD Vectorization:

- **Process multiple values simultaneously** - 8 values per CPU instruction
- **Cache-friendly** - columnar layout reduces memory access
- **Automatic optimization** - compiler generates efficient code

</div>

<!--
- Arrow separates data representation from compute operations
- Data structures define how data is laid out in memory
- Compute kernels are independent functions that operate on this data
- You can compose different kernels together (filter → aggregate → sort)
- SIMD = Single Instruction Multiple Data - modern CPUs have 256-bit or 512-bit registers
- Instead of processing one value at a time, you can process 8 32-bit integers simultaneously
- This is why columnar formats are so much faster for analytics
- Each kernel can be optimized independently and combined with others
- Arrow also supports complex nested types like Lists, Structs, and Maps
- The newest addition is the Variant type which can represent semi-structured data like JSON but in columnar format
- This means you can have the flexibility of JSON with the performance of columnar storage
-->

---

<!-- _footer: 📦 [arrow-rs](https://crates.io/crates/arrow) -->

```rust
use arrow::array::{Int64Array, StringArray};
use arrow::compute::kernels::aggregate;
use arrow::record_batch::RecordBatch;

// Create arrays with event data
let user_ids = Int64Array::from(vec![1, 2, 1, 3, 2, 1]);
let events = StringArray::from(vec![
    "product_view", "add_to_cart", "product_view", 
    "purchase", "product_view", "purchase"
]);

// Group and aggregate with SIMD optimization
let batch = RecordBatch::try_from_iter(vec![
    ("user_id", Arc::new(user_ids)),
    ("event_type", Arc::new(events)),
])?;

// Fast vectorized operations
let view_count = aggregate::sum(&view_array)?;
```

<!--
- This shows the fundamental Arrow building blocks in Rust
- Arrays are strongly typed and memory-efficient
- RecordBatch is like a DataFrame row group
- All operations are vectorized automatically
- This is the foundation that DataFusion and Polars build on top of
-->

---

<!-- _footer: 📦 [datafusion](https://crates.io/crates/datafusion) -->

![img w:500](assets/datafusion.png)

- **Query engine** built on Apache Arrow
- **Query files** - Parquet, CSV, JSON from local disk or cloud object stores
- **Very fast** - Competitive performance with [polars](https://pola.rs) and [duckdb](https://duckdb.org/)

<!--
- DataFusion was initially created by Andy Grove, who is now an Apache Arrow PMC member
- Currently primarily maintained by InfluxDB as they use it to build their time series database engine
- Has a large and active community of contributors from various companies and projects
- Many other projects are built on top of DataFusion - it's becoming the de facto SQL engine for Arrow
- InfluxDB's investment shows this is production-ready technology, not just an experimental project
-->

---

<!-- _footer: 📦 [datafusion](https://crates.io/crates/datafusion)\n📦 [polars](https://crates.io/crates/polars) -->

# What is a Query Engine?

![bg contain right:35%](assets/query_engines.png)

<div data-marpit-fragment>

### Core Function:

- Takes a declarative query
- Plans execution
- Executes the plan

</div>

<div data-marpit-fragment>

### Standalone vs RDBMS:

- **Standalone**: Just the query processing core, lightweight and embeddable
- **RDBMS**: Query engine + user management + transactions + durability + ...

</div>

<!--
- A query engine's fundamental job is query planning and execution optimization
- It takes declarative queries (what you want) and figures out imperative execution (how to get it)
- Standalone query engines extract just this core functionality
- This makes them lightweight libraries instead of infrastructure you need to operate
- Perfect for analytics where you don't need traditional database features
- Examples: DataFusion, DuckDB, Polars - all embeddable query processing engines
-->

---

![bg right](assets/code_examples.png)

# Code Examples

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
- All operations are lazy - nothing executes until write_parquet is called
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

![bg contain right:32%](assets/delta_table.png)

# Lakehouse Table Formats

<div data-marpit-fragment>

- **Metadata layer** on top of Parquet files in object storage
- **Transaction logs** track all changes and file locations
- **ACID guarantees** without traditional databases

</div>

<div data-marpit-fragment>

### Popular Table Formats:

- **Apache Iceberg** - originally by Netflix
- **Delta Lake** - Databricks' format
- **DuckLake** - super new from the folks at DuckDB

</div>

---

<!-- _footer: 📦 [delta-rs](https://crates.io/crates/deltalake) -->

![bg contain left:20%](assets/deltars.svg)

# Delta-rs: Delta Lake for Rust

<div data-marpit-fragment>

- **Native Rust implementation** of Delta Lake protocol
- **DataFusion integration** - query Delta tables directly
- **Object store support** - works with S3, Azure, GCS, local files

</div>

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
- Unlike the original Scala version, it's designed to be embedded as a library
- Time travel is incredibly useful for debugging data pipeline issues
- Schema evolution handles the common case of adding tracking fields over time
- Compaction automatically merges small files to maintain query performance
- This gives us enterprise-grade data management capabilities in a Rust binary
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

# Complete Analytics Pipeline

![img](assets/data_ingestion_complete.png)

<div data-marpit-fragment>

- **kafka-delta-ingest**: Continuously writes Kafka data to Delta tables
- **Delta Lake**: ACID storage
- **Analytics Service**: Builds exportable reports using DataFusion

</div>

<!--
- This is our complete pipeline from browser click to business insight
- kafka-delta-ingest is a standalone service that bridges Kafka and Delta Lake
- It handles batching, retries, and schema evolution automatically
- Delta Lake gives us reliability without database overhead
- Our analytics service can query the latest data as soon as it's written
- The entire stack costs <$100/month vs $7000+/year for traditional approaches
-->

---

# Medallion Architecture

<div data-marpit-fragment>

### 🥉 Bronze Layer (Raw)

- **Raw event data** generally append only

</div>

<div data-marpit-fragment>

### 🥈 Silver Layer (Cleaned)

- **Validated and deduplicated** data
- **Enrichment** add operational data info

</div>

<div data-marpit-fragment>

### 🥇 Gold Layer (Aggregated)

- **Business-ready datasets** - pre-aggregated metrics

</div>

<!--
- Medallion architecture (bronze/silver/gold) is the standard pattern for data lakes
- Bronze preserves everything - you can always reprocess if logic changes
- Silver is where you clean up data quality issues and apply business rules
- Gold layer contains your high-value, query-optimized datasets
- Each layer uses Delta tables with different retention policies
- DataFusion processes data between layers with SQL or DataFrame operations
- This pattern scales from gigabytes to petabytes
-->

--- 

# Thank You!

**GitHub:** [@vigimite](https://github.com/vigimite)
**Email:** michelevig@protonmail.com
