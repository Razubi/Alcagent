use alc_core::{PrisonerId, SimTime};
use alc_events::{EventKind, WorldEvent};
use sumo::Sim;

#[test]
fn causality_explanation_surface() {
    let mut sim = Sim::new(1);
    let kinds = vec![
        EventKind::GangFormed,
        EventKind::GangRecruit,
        EventKind::GangDisbanded,
        EventKind::GangClash,
        EventKind::EscapeAttempt,
        EventKind::ContrabandFound,
        EventKind::ParoleGranted,
        EventKind::ParoleDenied,
        EventKind::LeadershipDispute,
    ];

    for (i, kind) in kinds.iter().enumerate() {
        let e = WorldEvent::new(
            (i + 1) as u64,
            SimTime { secs: 1000 + i as u64 },
            *kind,
            format!("Explanation test for {:?}", kind),
        )
        .with_actor(1)
        .with_cause(format!("Reason for {:?}", kind));

        // Record in primary log
        sim.record_incident(e);

        // Also record in sidecar for causality chain
        let prisoner_id = PrisonerId(1);
        let incident_id_num = (i + 1) as u64;
        let loc = format!("Explanation test location for {:?}", kind);
        let mut incident = sumo::incidents::Incident::new(
            *kind,
            sim.world.time,
            loc,
            vec![prisoner_id],
        )
        .severity(0.8)
        .with_cause(incident_id_num)
        .with_consequence(incident_id_num);

        // Add causal link so the explanation shows "Causal factors:"
        incident = incident.with_causal_link(sumo::incidents::CausalLink {
            source_id: incident_id_num,
            is_incident: false,
            description: format!("Reason for {:?}", kind),
        });

        sim.record_sidecar_incident(incident);
    }

    let records = sim.incident_records();
    assert_eq!(records.len(), kinds.len(), "expected {} records, got {}", kinds.len(), records.len());

    for record in records {
        let explanation = sim.explain_incident(record.id);
        assert!(explanation.is_some(), "explanation should exist for record.id={}", record.id);
        let explanation = explanation.unwrap();

        // The explanation should contain the incident header
        let expected_header = format!("Incident #{}", record.id);
        assert!(
            explanation.contains(&expected_header),
            "explanation should contain 'Incident #{}', got: {}",
            expected_header,
            explanation
        );

        // The explanation should contain "Causal factors:"
        assert!(
            explanation.contains("Causal factors:"),
            "explanation should contain 'Causal factors:', got: {}",
            explanation
        );

        // The explanation should contain "Reason for"
        assert!(
            explanation.contains("Reason for"),
            "explanation should contain 'Reason for', got: {}",
            explanation
        );
    }
}