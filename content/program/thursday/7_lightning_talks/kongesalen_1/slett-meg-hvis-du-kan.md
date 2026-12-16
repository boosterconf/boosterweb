---
title: "Slett meg hvis du kan"
talk_type: "Lightning Talk"
type: talk
starts_at: 2027-03-18T16:00:00+01:00
ends_at: 2027-03-18T16:10:00+01:00
weight: 4
authors:
    - Peter Ryen Bull

---
GDPR gir kundene rett til å bli slettet. Når en kunde vil bli slettet fra en stor organisasjon, får utviklerne ofte en vanskelig jobb med å gjennomføre dette.  

For data finnes sjelden bare ett sted. De finnes i logger, datavarehus, og  rapporter, og hos kafka-konsumenter. Og om du klarer å slette alt i dag, hvordan hindrer vi en gammel backup å legge kunden tilbake senere?

I denne lyntalen ser vi på forskjellen mellom soft- og hard delete, crypto-shredding, event-driven deletion og de mønstrene gjør sletting mulig gjennom en moderne techstack, slik at en kunde faktisk kan slettes på tvers av systemer.
