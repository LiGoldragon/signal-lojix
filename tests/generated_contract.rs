use signal::{ByteViewable, Restorable, Signal, Signalizable};
use signal_lojix::{
    ConfigurationReceipt, GenerationSelection, LojixNexusConfiguration, NodeSelector, Query,
    Response, TestDefaultsChoice,
};

fn node_selection() -> Query {
    Query::QueryGenerations(GenerationSelection::ByNode(NodeSelector {
        cluster_name: "production.eu".into(),
        node_name: ".state/cache".into(),
        requested_generation_artifact_option: None,
    }))
}

fn configuration() -> LojixNexusConfiguration {
    LojixNexusConfiguration {
        ordinary_socket_path: "/run/lojix/ordinary.sock".into(),
        ordinary_socket_mode: 0o660,
        owner_socket_path: "/run/lojix/meta.sock".into(),
        owner_socket_mode: 0o600,
        state_directory_path: "/var/lib/lojix".into(),
        daemon_host: "deployment.host".into(),
        test_defaults_choice: TestDefaultsChoice::NoTestDefaults,
    }
}

#[cfg(feature = "datom")]
fn gold_horizon_definition() -> horizon_lib::HorizonDefinition {
    use datom_codec::Decimal;

    horizon_lib::HorizonDefinition {
        horizon_configuration: horizon_lib::HorizonConfiguration {
            generic_nodes: vec![horizon_lib::NodeDefinition {
                node_name: "opencode-test".into(),
                node_variant: horizon_lib::NodeVariant::Live(horizon_lib::LiveDefinition {}),
                first_magnitude: horizon_lib::Magnitude::Min,
                second_magnitude: horizon_lib::Magnitude::Min,
                machine_definition: horizon_lib::MachineDefinition::Metal(
                    horizon_lib::Metal_Data {
                        architecture: horizon_lib::Architecture::X86_64,
                        hardware: horizon_lib::Hardware {
                            integer: 1,
                            model_name_option: None,
                            mother_board_option: None,
                            first_integer_option: None,
                            second_integer_option: None,
                            location_option: None,
                        },
                    },
                ),
                node_environment: horizon_lib::NodeEnvironment {
                    keyboard: horizon_lib::Keyboard::Qwerty,
                    compressed_swap_option: None,
                },
                node_network: horizon_lib::NodeNetwork {
                    link_local_ip_vector: vec![],
                    node_ip_option: None,
                    wireguard_pub_key_option: None,
                    wireguard_proxy_vector: vec![],
                    router_interfaces_option: Some(horizon_lib::RouterInterfaces {
                        first_interface: "enp1s0".into(),
                        second_interface: "wlp2s0".into(),
                        wlan_band: horizon_lib::WlanBand::FiveG,
                        integer: 36,
                        wlan_standard: horizon_lib::WlanStandard::Wifi6,
                        secret_reference_option: Some(horizon_lib::SecretReference {
                            secret_name: "router-wifi-password".into(),
                        }),
                        backup_wireless_option: None,
                        country_code: "MX".into(),
                    }),
                },
                node_keys: horizon_lib::NodeKeys {
                    ssh_pub_key: "ssh-ed25519 AAAAfixture".into(),
                    nix_pub_key_option: None,
                    yggdrasil_key_option: None,
                },
                boolean_option: None,
                capabilities: vec![
                    horizon_lib::NodeCapability::OpenCodeTesting("li".into()),
                    horizon_lib::NodeCapability::Router(horizon_lib::NoSettings {}),
                    horizon_lib::NodeCapability::TailnetController(
                        horizon_lib::TailnetController_Data {
                            certificate_authority_option: Some(
                                "-----BEGIN CERTIFICATE-----fixture".into(),
                            ),
                            tls_certificate_reference: horizon_lib::TlsCertificateReference {
                                secret_name: "headscale-tls-certificate".into(),
                            },
                            tls_key_reference: horizon_lib::TlsKeyReference {
                                secret_name: "headscale-tls-key".into(),
                            },
                        },
                    ),
                    horizon_lib::NodeCapability::TailnetClient(horizon_lib::SecretReference {
                        secret_name: "tailnet-preauth-key".into(),
                    }),
                    horizon_lib::NodeCapability::UsbDownlink(horizon_lib::UsbDownlink_Data {
                        ipv4_cidr: "10.47.0.1/24".into(),
                    }),
                ],
                fixed_location_option: Some(horizon_lib::FixedLocation {
                    first_decimal: Decimal::try_from(19.4326).expect("finite latitude"),
                    second_decimal: Decimal::try_from(-99.1332).expect("finite longitude"),
                    third_decimal: Decimal::try_from(2_240.0).expect("finite altitude"),
                    fourth_decimal: Decimal::try_from(3.5).expect("finite accuracy"),
                }),
            }],
            domain_configuration: horizon_lib::DomainConfiguration {
                string: "internal.invalid".into(),
                domain_name_vector: vec![],
            },
        },
        cluster_definition: horizon_lib::ClusterDefinition {
            cluster_name: "production.eu".into(),
            cluster_nodes: vec![],
            generic_node_names: vec!["opencode-test".into()],
            users: vec![],
            domains: vec![],
            cluster_trust: horizon_lib::ClusterTrust {
                magnitude: horizon_lib::Magnitude::Zero,
                cluster_trust_entry_vector: vec![],
                node_trust_entry_vector: vec![],
                user_trust_entry_vector: vec![],
            },
        },
    }
}

#[test]
fn peer_bytes_restore_typed_query_and_response() {
    let query = node_selection();
    let sent = query.signalize().expect("signalize query");
    assert!(!sent.bytes().is_empty());
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore query"), query);

    let response = failed_deployment_response();
    let sent = response.signalize().expect("signalize response");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore response"), response);
}

#[test]
fn retirement_action_and_terminal_reasons_cross_fresh_peer_bytes() {
    let response = retirement_deployment_response();
    let sent = response.signalize().expect("signalize retirement records");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(
        received.restore().expect("restore retirement records"),
        response
    );
}

#[test]
fn configure_query_and_desired_state_receipt_cross_fresh_peer_bytes() {
    let query = Query::Configure(configuration());
    let sent = query.signalize().expect("signalize Configure query");
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore Configure query"), query);

    let response = Response::Configured(ConfigurationReceipt {
        lojix_nexus_configuration: configuration(),
        meta_configure_occurred: false,
    });
    let sent = response.signalize().expect("signalize receipt");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore receipt"), response);
}

#[cfg(feature = "datom")]
fn assert_horizon_definition_crosses_archive_and_datom(definition: horizon_lib::HorizonDefinition) {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let configuration = LojixNexusConfiguration {
        test_defaults_choice: TestDefaultsChoice::TestDefaults(signal_lojix::TestDefaults {
            cluster_name: "production.eu".into(),
            node_name: "opencode-test".into(),
            test_mode: signal_lojix::TestMode::Hermetic,
            flake_reference: "github:LiGoldragon/CriomOS".into(),
            nix_system: "x86_64-linux".into(),
            deployment_output_selector: signal_lojix::DeploymentOutputSelector {
                flake_attribute: "checks.x86_64-linux.contract".into(),
            },
            horizon_definition_option: Some(definition),
        }),
        ..configuration()
    };
    let sent = configuration
        .signalize()
        .expect("signalize Gold definition");
    let received = Signal::<LojixNexusConfiguration>::from(sent.bytes().to_vec());
    assert_eq!(
        received.restore().expect("restore Gold definition"),
        configuration
    );
    let rendered = configuration
        .clone()
        .datomize(vec![])
        .protosize()
        .textualize();
    let restored = Potential::<LojixNexusConfiguration>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore Gold definition from Datom");
    assert_eq!(restored, configuration);
}

#[cfg(feature = "datom")]
#[test]
fn peer_bytes_restore_gold_opencode_testing_horizon_definition() {
    assert_horizon_definition_crosses_archive_and_datom(gold_horizon_definition());
}

#[cfg(feature = "datom")]
#[test]
fn a_user_key_carrying_agent_stack_and_stable_codex_crosses_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.cluster_definition.users = vec![horizon_lib::UserDefinition {
        user_name: "li".into(),
        user_role: horizon_lib::UserRole::Code,
        magnitude: horizon_lib::Magnitude::Max,
        keyboard: horizon_lib::Keyboard::Colemak,
        style: horizon_lib::Style::Emacs,
        github_id_option: Some("li".into()),
        boolean_option: Some(true),
        user_pub_key_vector: vec![horizon_lib::UserPubKey {
            node_name: "opencode-test".into(),
            ssh_pub_key: "AAAAuser".into(),
            keygrip: "keygrip".into(),
            user_capability_vector: vec![
                horizon_lib::UserCapability::AgentStack,
                horizon_lib::UserCapability::StableCodex,
            ],
        }],
        editor_option: Some(horizon_lib::Editor::Emacs),
        text_size_option: Some(horizon_lib::TextSize::Large),
        synchronization_vector: Vec::new(),
    }];
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn a_git_server_capability_crosses_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.horizon_configuration.generic_nodes[0]
        .capabilities
        .push(horizon_lib::NodeCapability::GitServer(
            horizon_lib::NoSettings {},
        ));
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn wired_repair_capabilities_cross_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.horizon_configuration.generic_nodes[0]
        .capabilities
        .extend([
            horizon_lib::NodeCapability::RouterUsbParentPowerOn(vec![
                horizon_lib::RouterUsbParentPowerIdentity {
                    pci_controller_address: "0000:c7:00.0".into(),
                    integer: 2,
                    usb_vendor_id: "0b95".into(),
                    usb_product_id: "1790".into(),
                    usb_device_revision: "0200".into(),
                    usb_serial_number: "00000000009525".into(),
                },
            ]),
            horizon_lib::NodeCapability::PreferredWiredInternet("enp0s31f6".into()),
        ]);
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn headroom_in_test_defaults_crosses_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.horizon_configuration.generic_nodes[0]
        .capabilities
        .push(horizon_lib::NodeCapability::Headroom(
            horizon_lib::Headroom {
                low_watermark: 8,
                high_watermark: 21,
            },
        ));
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn datom_round_trip_preserves_bare_punctuation_strings() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let query = node_selection();
    let rendered = query.clone().datomize(vec![]).protosize().textualize();
    assert!(rendered.contains("production.eu"));
    assert!(rendered.contains(".state/cache"));

    let mut pending = Potential::<Query>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore datom query");
    assert_eq!(restored, query);
}

#[cfg(feature = "datom")]
#[test]
fn datom_round_trip_preserves_named_response_payload() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let response = failed_deployment_response();
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    let mut pending = Potential::<Response>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore datom response");
    assert_eq!(restored, response);

    let retirement_response = retirement_deployment_response();
    let rendered = retirement_response
        .clone()
        .datomize(vec![])
        .protosize()
        .textualize();
    let mut pending = Potential::<Response>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore retirement Datom response");
    assert_eq!(restored, retirement_response);
}

/// Durable retirement uses the same deployment record and terminal family;
/// its typed action carries the fact that no activation or flake occurred.
fn retirement_deployment_response() -> Response {
    use signal_lojix::{
        ActivationEffect, DatabaseMarker, DeploymentEnvironment, DeploymentLifecycle,
        DeploymentRecord, DeploymentRequestIdentity, DeploymentTerminal, DeploymentTerminalReason,
        GenerationArtifact, GenerationListing, RequestedDeploymentAction, SourceRevisionPolicy,
    };

    let marker = DatabaseMarker {
        commit_sequence: 53,
        state_digest: 97,
    };
    let outcomes = [
        (
            311,
            DeploymentLifecycle::Completed,
            DeploymentTerminal::Succeeded,
        ),
        (
            312,
            DeploymentLifecycle::Rejected,
            DeploymentTerminal::Rejected(DeploymentTerminalReason::UnknownEnvironment),
        ),
        (
            313,
            DeploymentLifecycle::Rejected,
            DeploymentTerminal::Rejected(DeploymentTerminalReason::EnvironmentLive),
        ),
        (
            314,
            DeploymentLifecycle::Rejected,
            DeploymentTerminal::Rejected(DeploymentTerminalReason::EnvironmentPinned),
        ),
    ];
    let records = outcomes
        .into_iter()
        .map(
            |(deployment_identifier, lifecycle, terminal)| DeploymentRecord {
                deployment_identifier,
                generation_identifier: deployment_identifier + 100,
                deployment_request_identity: DeploymentRequestIdentity {
                    deployment_environment: DeploymentEnvironment::UserEnvironment("ada".into()),
                    cluster_name: "fixture-cluster".into(),
                    node_name: "fixture-node".into(),
                    generation_artifact: GenerationArtifact::UserEnvironment,
                    requested_deployment_action:
                        RequestedDeploymentAction::UserEnvironmentRetirement,
                    activation_effect: ActivationEffect::UserEnvironmentRetirement,
                    source_revision_policy: SourceRevisionPolicy::NoFlakeSource,
                    immutable_revision_option: None,
                },
                admission_marker_option: Some(marker.clone()),
                deployment_lifecycle: lifecycle,
                terminal_marker_option: Some(marker.clone()),
                deployment_terminal_option: Some(terminal),
            },
        )
        .collect();
    Response::GenerationsQueried(GenerationListing {
        generation_vector: vec![],
        deployment_record_vector: records,
        database_marker: marker,
    })
}

/// A terminal deployment record whose failure carries the evidence a retry
/// needs: the command that failed, its exit code, and the bounded detail it
/// printed. This is the falsifiable specification of the failure surface.
fn failed_deployment_response() -> Response {
    use signal_lojix::{
        ActivationEffect, DatabaseMarker, DeploymentEnvironment, DeploymentFailure,
        DeploymentFailureStage, DeploymentLifecycle, DeploymentRecord, DeploymentRequestIdentity,
        DeploymentTerminal, DeploymentTerminalReason, FailedCommand, FailureEvidence,
        GenerationArtifact, GenerationListing, RequestedDeploymentAction, SourceRevisionPolicy,
        UserEnvironmentAction,
    };
    let marker = DatabaseMarker {
        commit_sequence: 9,
        state_digest: 17,
    };
    Response::GenerationsQueried(GenerationListing {
        generation_vector: vec![],
        deployment_record_vector: vec![DeploymentRecord {
            deployment_identifier: 190,
            generation_identifier: 41,
            deployment_request_identity: DeploymentRequestIdentity {
                deployment_environment: DeploymentEnvironment::UserEnvironment("li".into()),
                cluster_name: "goldragon".into(),
                node_name: "ouranos".into(),
                generation_artifact: GenerationArtifact::UserEnvironment,
                requested_deployment_action: RequestedDeploymentAction::UserEnvironment(
                    UserEnvironmentAction::ActivateNow,
                ),
                activation_effect: ActivationEffect::LiveActivation,
                source_revision_policy: SourceRevisionPolicy::RequireImmutable,
                immutable_revision_option: None,
            },
            admission_marker_option: Some(marker.clone()),
            deployment_lifecycle: DeploymentLifecycle::Failed,
            terminal_marker_option: Some(marker.clone()),
            deployment_terminal_option: Some(DeploymentTerminal::Failed(DeploymentFailure {
                deployment_failure_stage: DeploymentFailureStage::Activate,
                deployment_terminal_reason: DeploymentTerminalReason::ActivationFailed,
                failure_evidence_option: Some(FailureEvidence {
                    failed_command_option: Some(FailedCommand {
                        command_program: "ssh".into(),
                        command_argument_vector: vec![
                            "li@ouranos".into(),
                            "nix-env --profile /nix/var/nix/profiles/per-user/li/home-manager --set /nix/store/x-home".into(),
                        ],
                        exit_code_option: Some(1),
                    }),
                    failure_detail: "Activating vscodium: managed extensions inconsistent".into(),
                    detail_truncated: false,
                }),
            })),
        }],
        database_marker: marker,
    })
}

/// A closure copy that failed. `nix copy` engages no builder, so the copy
/// stage names itself rather than borrowing `BuilderUnreachable`. This example
/// is the falsifiable specification of that reason's place on the wire.
fn failed_closure_copy_response() -> Response {
    use signal_lojix::{
        ActivationEffect, DatabaseMarker, DeploymentEnvironment, DeploymentFailure,
        DeploymentFailureStage, DeploymentLifecycle, DeploymentRecord, DeploymentRequestIdentity,
        DeploymentTerminal, DeploymentTerminalReason, FailedCommand, FailureEvidence,
        GenerationArtifact, GenerationListing, HostDeployAction, RequestedDeploymentAction,
        SourceRevisionPolicy,
    };
    let marker = DatabaseMarker {
        commit_sequence: 31,
        state_digest: 44,
    };
    Response::GenerationsQueried(GenerationListing {
        generation_vector: vec![],
        deployment_record_vector: vec![DeploymentRecord {
            deployment_identifier: 212,
            generation_identifier: 57,
            deployment_request_identity: DeploymentRequestIdentity {
                deployment_environment: DeploymentEnvironment::HostEnvironment,
                cluster_name: "goldragon".into(),
                node_name: "ouranos".into(),
                generation_artifact: GenerationArtifact::CompleteHost,
                requested_deployment_action: RequestedDeploymentAction::Host(
                    HostDeployAction::ActivateNow,
                ),
                activation_effect: ActivationEffect::LiveActivation,
                source_revision_policy: SourceRevisionPolicy::RequireImmutable,
                immutable_revision_option: None,
            },
            admission_marker_option: Some(marker.clone()),
            deployment_lifecycle: DeploymentLifecycle::Failed,
            terminal_marker_option: Some(marker.clone()),
            deployment_terminal_option: Some(DeploymentTerminal::Failed(DeploymentFailure {
                deployment_failure_stage: DeploymentFailureStage::CopyClosure,
                deployment_terminal_reason: DeploymentTerminalReason::ClosureCopyFailed,
                failure_evidence_option: Some(FailureEvidence {
                    failed_command_option: Some(FailedCommand {
                        command_program: "nix".into(),
                        command_argument_vector: vec![
                            "copy".into(),
                            "--substitute-on-destination".into(),
                            "--to".into(),
                            "ssh-ng://root@ouranos".into(),
                            "/nix/store/x-nixos-system".into(),
                        ],
                        exit_code_option: Some(1),
                    }),
                    failure_detail: "error: cannot open connection to remote store".into(),
                    detail_truncated: false,
                }),
            })),
        }],
        database_marker: marker,
    })
}

#[test]
fn a_failed_closure_copy_crosses_peer_bytes_naming_its_own_stage() {
    let response = failed_closure_copy_response();
    let sent = response.signalize().expect("signalize copy failure");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore copy failure"), response);
}

#[cfg(feature = "datom")]
#[test]
fn a_failed_closure_copy_renders_its_own_reason_in_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let response = failed_closure_copy_response();
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    assert!(
        rendered.contains("ClosureCopyFailed"),
        "a copy failure names the copy stage, not a builder: {rendered}"
    );
    assert!(
        !rendered.contains("BuilderUnreachable"),
        "no builder is engaged by a copy: {rendered}"
    );
    let mut pending = Potential::<Response>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore datom copy failure");
    assert_eq!(restored, response);
}

/// One committed phase event as a deployment watch writes it: the terminal
/// event of a deployment that succeeded, carrying its revision and terminal.
fn observed_phase_event_response() -> Response {
    use signal_lojix::{DatabaseMarker, DeploymentPhase, DeploymentPhaseEvent, DeploymentTerminal};
    Response::DeploymentPhaseObserved(DeploymentPhaseEvent {
        deployment_identifier: 190,
        generation_identifier: 41,
        cluster_name: "goldragon".into(),
        node_name: "ouranos".into(),
        deployment_phase: DeploymentPhase::Completed,
        event_log_position: 7,
        transition_marker: DatabaseMarker {
            commit_sequence: 12,
            state_digest: 33,
        },
        immutable_revision_option: Some("0123456789abcdef0123456789abcdef01234567".into()),
        deployment_terminal_option: Some(DeploymentTerminal::Succeeded),
    })
}

#[test]
fn an_observed_phase_event_crosses_peer_bytes() {
    let response = observed_phase_event_response();
    let sent = response
        .signalize()
        .expect("signalize observed phase event");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(
        received.restore().expect("restore observed phase event"),
        response
    );
}

#[cfg(feature = "datom")]
#[test]
fn an_observed_phase_event_crosses_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let response = observed_phase_event_response();
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    assert!(
        rendered.starts_with("DeploymentPhaseObserved."),
        "an observed event is headed by its output: {rendered}"
    );
    let mut pending = Potential::<Response>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore datom observed phase event");
    assert_eq!(restored, response);
}

#[cfg(feature = "datom")]
#[test]
fn horizon_0_23_capabilities_in_test_defaults_cross_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.horizon_configuration.generic_nodes[0]
        .capabilities
        .extend([
            horizon_lib::NodeCapability::MemoryCeiling(horizon_lib::MemoryCeiling {
                user_share: 60,
                system_share: 20,
            }),
            horizon_lib::NodeCapability::BatteryCare(horizon_lib::BatteryCare {
                resume: 75,
                limit: 80,
                full_every: 30,
            }),
            horizon_lib::NodeCapability::MediaCenter(horizon_lib::MediaCenter {
                media_center_startup: horizon_lib::MediaCenterStartup::ByHand,
            }),
        ]);
    for user in &mut definition.cluster_definition.users {
        for key in &mut user.user_pub_key_vector {
            key.user_capability_vector
                .push(horizon_lib::UserCapability::NexusDevelopment);
        }
    }
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[test]
fn each_query_variation_is_an_input_of_its_own_and_crosses_peer_bytes() {
    use signal_lojix::{DeploymentLookup, EventLogRange, GenerationLookup, TestRunLookup};

    for query in [
        node_selection(),
        Query::QueryGenerations(GenerationSelection::ByDeployment(DeploymentLookup {
            deployment_identifier: 13,
        })),
        Query::QueryGenerations(GenerationSelection::ByGeneration(GenerationLookup {
            generation_identifier: 42,
        })),
        Query::QueryTestRuns(TestRunLookup {
            cluster_name: "goldragon".into(),
            node_name: "ouranos".into(),
            test_run_identifier_option: None,
        }),
        Query::QueryEventLog(EventLogRange {
            first_event_log_position: 0,
            second_event_log_position: 18,
        }),
    ] {
        let sent = query.signalize().expect("signalize query variation");
        let received = Signal::<Query>::from(sent.bytes().to_vec());
        assert_eq!(received.restore().expect("restore query variation"), query);
    }
}

fn unreadable_store_rejection() -> Response {
    use signal_lojix::{DatabaseMarker, MarkedQueryRejection, QueryRejectionReason, RejectedQuery};

    Response::QueryRejected(RejectedQuery::Marked(MarkedQueryRejection {
        query_rejection_reason: QueryRejectionReason::StoreUnreadable,
        database_marker: DatabaseMarker {
            commit_sequence: 9,
            state_digest: 4,
        },
    }))
}

#[test]
fn an_unreadable_store_is_its_own_query_rejection_across_peer_bytes() {
    let response = unreadable_store_rejection();
    let sent = response
        .signalize()
        .expect("signalize unreadable-store rejection");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(
        received
            .restore()
            .expect("restore unreadable-store rejection"),
        response
    );
}

#[cfg(feature = "datom")]
#[test]
fn an_unreadable_store_rejection_names_itself_in_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let response = unreadable_store_rejection();
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    assert!(
        rendered.contains("QueryRejected.Marked") && rendered.contains("StoreUnreadable"),
        "an unreadable store names itself: {rendered}"
    );
    let restored = Potential::<Response>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore unreadable-store rejection");
    assert_eq!(restored, response);
}

fn unreadable_commit_sequence_rejection() -> Response {
    Response::QueryRejected(signal_lojix::RejectedQuery::CommitSequenceUnreadable)
}

#[test]
fn an_unreadable_commit_sequence_is_its_own_query_rejection_across_peer_bytes() {
    let response = unreadable_commit_sequence_rejection();
    let sent = response
        .signalize()
        .expect("signalize unreadable-commit-sequence rejection");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(
        received
            .restore()
            .expect("restore unreadable-commit-sequence rejection"),
        response
    );
}

#[cfg(feature = "datom")]
#[test]
fn an_unreadable_commit_sequence_rejection_carries_no_marker_in_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let response = unreadable_commit_sequence_rejection();
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    assert_eq!(rendered.trim(), "QueryRejected.CommitSequenceUnreadable");
    let restored = Potential::<Response>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore unreadable-commit-sequence rejection");
    assert_eq!(restored, response);
}
