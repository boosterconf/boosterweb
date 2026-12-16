---
title: "Optimizing Land-Based Fish Feeding with Node-RED"
talk_type: "Experience report"
type: talk
starts_at: 2027-03-19T11:20:00+01:00
ends_at: 2027-03-19T11:50:00+01:00
weight: 2
authors:
    - Øivind Heggland

---
This isn’t just another IoT demo—it’s a real, deployed, and continuously evolving industrial system that feeds hundreds of thousands of fish every day using Node-RED.

In this experience report, I will share how Aquateknikk transformed a fragile, PLC-dependent legacy setup into a resilient, containerized IIoT platform for land-based fish farming. Today, this system operates across more than 25 locations, utilizing 10 to 40 autonomous Raspberry Pi edge devices per site to calculate and execute critical feeding schedules, backed by a local master server for operator control and central infrastructure.

We will dive into the technical realities of this transformation. You will see how Raspberry Pis function as crucial edge compute nodes, how we bridged the gap to industrial hardware—moving from heavy Modbus polling to native MQTT with Moxa ioThinx remote I/O modules—and how we handle container builds and remote edge updates across firewalled sites using Azure DevOps, local Docker registries, and MQTT triggers.

I will also share the messy reality of industrial IoT—including the manual deployment bottlenecks and architectural obstacles we are still trying to solve as we scale.

Whether you’re building smart factories, automating greenhouses, or just want to see Node-RED operating at scale, this talk will inspire, inform, and maybe even make you laugh (and yes, we do use a “frontend for backend and backend for frontend” architecture).
