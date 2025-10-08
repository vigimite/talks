# Data Engineering with Rust

## Abstract

Data engineering has long been the domain of JVM-based and Python ecosystems—think Apache Spark, Hadoop, and pandas.
Rust’s performance, safety, and growing ecosystem now make it an ideal choice for building high-throughput, low-latency data pipelines.
In this talk, you’ll learn how to harness crates like **arrow-rs**, **datafusion**, and **delta-rs** to ingest, transform, store, and query large datasets entirely in Rust.
We’ll explore real-world examples, benchmark comparisons against traditional tools, and best practices for architecting robust, production-ready pipelines.

## Talk Outline

1. **Introduction & Motivation**
   - Some background on the data engineering domain
      - Queries for analytics vs. Queries for applications
      - Columnar data storage (Apache Parquet)
      - DataFrame APIs
      - Query engines vs. a full RDBMS
      - Data pipeline orchestration
   - Why use rust for this task?
      - Growing ecosystem
      - Great performance
      - Error handling
      - Access to all of the rust tooling
2. **Key Crates Overview**
   - **arrow-rs**: In-memory columnar data, zero copy
   - **object_store**: Unified API for S3, GCS, local FS
   - **datafusion**: Rust based query engine
   - **delta-rs**: Rust implementation of the delta lake transaction protocol
3. **Building a Sample Pipeline**
   - Ingesting CSV/Parquet files from S3
   - Transforming data with DataFusion’s DataFrame DSL
   - Writing out the results to a delta table for downstream usage
4. **Performance Benchmarks**
   - Throughput and latency comparison vs. Spark/Pandas
   - Memory footprint analysis
   - Anecdotal example
5. **Best Practices & Patterns**
   - Data partitioning and concurrently processing data
   - Orchestration using an event driven architecture
   - Deploying rust pipelines to your infrastructure
   - Error handling and retry strategies
6. **Final thoughts**
   - Summarizing what was learned
   - Suggest further reading
   - Other crates in this space
      - polars
      - iceberg-rust
      - plotlars
      - serde_arrow
      - arrow_odbc

## Talk objectives

1. Show off the viability of rust in this space
2. Showcase all of the different crates that exist
3. Give a short overview on how to get started

## Motivation

When I started working as a tech-lead in a data engineering role at [COMPANY] I wanted to use rust as an alternative to the existing Scala/Python based data pipelines.
At the time the existing data pipelines were slow, unreliable and were costing [COMPANY] a lot of money.
We needed to find a solution to fix the reliability and performance issues so I decided to spend some time investigating using rust for this task as some of the main benefits of the
language are reliability and performance.
During the investigation I was surprised to find a rich ecosystem of crates that were, at that point, already quite mature (arrow-rs, datafusion, polars and eventually delta-rs). 
I spent some time rewriting the data ingestion part of the pipeline with datafusion as a sort of MVP and the results were really good. The pipeline was more reliable, faster, cheaper
and significantly easier to maintain.
This resulted in a decision to invest some time into re-writing almost all of the existing data pipelines using the patterns discovered in the MVP.
Another key part of this initiative was to remove our reliance on a very large and costly Postgres instance and replace it with cheap S3 storage.
In the end my team and I spent about a year re-architecting and re-writing all of our data pipelines from scratch in rust and managed to decrease run-times by up to 2 orders of magnitude
while increasing reliablity/maintainability and reducing cost.
