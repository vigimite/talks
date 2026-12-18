# Build your own cloud: a love letter to self-hosting

Talk given at the **Vienna Platform Meetup** (December 2026).

- Slides source: [slides.md](./slides.md)
- Rendered HTML: [slides.html](./slides.html)
- Exported PDF: [slides.pdf](./slides.pdf)

## Abstract

Managed cloud services are convenient, but what does that convenience actually cost?

Drawing on our experience running [beetl.io](https://beetl.io), this talk walks through building a production platform on Hetzner with OpenTofu, Kubernetes, and Argo CD, covering open-source alternatives to cloud managed services like PostgreSQL with CloudNativePG, S3-compatible storage with SeaweedFS, messaging with PGMQ / NATS JetStream / Strimzi / Apache Pulsar, ephemeral compute with Kubernetes Jobs / KEDA / Knative, networking with Cilium, and observability with the LGTM stack.

We compare real EU cloud costs and scaling curves across seven providers, look at reproducible CPU and storage benchmarks, break down what operational and compliance responsibilities actually shift when you self-host, and discuss how AI-assisted workflows paired with declarative GitOps make operating this stack approachable for small teams.

## Talk Outline

1. **Context & Workload**
   - What [beetl.io](https://beetl.io) builds and its high-level infrastructure footprint
2. **Where should I host this?**
   - Tier 1 hyperscalers (AWS, Google Cloud, Azure) vs. Tier 2 / EU clouds (DigitalOcean, Scaleway, OVHcloud, Hetzner)
   - Same-stack EU monthly cost comparison & 1 TB to 50 TB data-volume scaling
   - CPU cost-performance (CloudTally Nov 2026 kernel-build benchmark) & storage IOPS / local NVMe
   - Hetzner Cloud pros & cons
3. **How to build your own cloud**
   - Cluster foundation: `OpenTofu` + `kube-hetzner`, `Cilium` (eBPF + Hubble UI), `LGTM` observability, and `Argo CD` GitOps
   - Replacing managed services: `CloudNativePG`, `SeaweedFS`, `PGMQ` / `NATS JetStream` / `Strimzi` / `Apache Pulsar`, and `K8s Jobs` / `KEDA` / `Knative`
4. **Trade-offs, Reality & Wrap-up**
   - Responsibility matrix (managed vs. shared vs. manual)
   - Compliance & EU sovereignty (GDPR, Schrems II, ISO 27001 vs. inherited SOC 2 / HIPAA)
   - AI & GitOps guardrails
   - Real production bill comparison (Hetzner vs. AWS Frankfurt Graviton)
   - When Tier 1, Tier 2 managed EU, or self-hosting makes sense

## Building Slides Locally

Slides are written in [Marp](https://marp.app/):

```bash
# Live reload server
npx @marp-team/marp-cli -s --html building_your_own_cloud

# Export HTML and PDF
npx @marp-team/marp-cli --html building_your_own_cloud/slides.md -o building_your_own_cloud/slides.html
npx @marp-team/marp-cli --html --allow-local-files --pdf building_your_own_cloud/slides.md -o building_your_own_cloud/slides.pdf
```
