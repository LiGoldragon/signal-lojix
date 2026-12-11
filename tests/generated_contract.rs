use signal::{ByteViewable, Restorable, Signal, Signalizable};
use signal_lojix::{
    ClusterName, ConfigurationReceipt, DaemonHost, GenerationSelection, Input,
    LojixNexusConfiguration, MarkedQueryRejection, MetaConfigureOccurred, NodeName, NodeSelector,
    OrdinarySocketMode, OrdinarySocketPath, Output, OwnerSocketMode, OwnerSocketPath,
    StateDirectoryPath, TestDefaultsChoice,
};

fn node_selection() -> Input {
    Input::QueryGenerations(GenerationSelection::ByNode(NodeSelector {
        cluster_name: ClusterName("production.eu".into()),
        node_name: NodeName(".state/cache".into()),
        requested_generation_artifact_option: None,
    }))
}

fn configuration() -> LojixNexusConfiguration {
    LojixNexusConfiguration {
        ordinary_socket_path: OrdinarySocketPath("/run/lojix/ordinary.sock".into()),
        ordinary_socket_mode: OrdinarySocketMode(0o660),
        owner_socket_path: OwnerSocketPath("/run/lojix/meta.sock".into()),
        owner_socket_mode: OwnerSocketMode(0o600),
        state_directory_path: StateDirectoryPath("/var/lib/lojix".into()),
        daemon_host: DaemonHost("deployment.host".into()),
        test_defaults_choice: TestDefaultsChoice::NoTestDefaults,
    }
}

#[cfg(feature = "datom")]
fn gold_horizon_definition() -> horizon_lib::HorizonDefinition {
    use datom_codec::Decimal;

    horizon_lib::HorizonDefinition {
        horizon_configuration: horizon_lib::HorizonConfiguration {
            generic_nodes: horizon_lib::GenericNodes(vec![horizon_lib::NodeDefinition {
                node_name: horizon_lib::NodeName("opencode-test".into()),
                node_variant: horizon_lib::NodeVariant::Live(horizon_lib::LiveDefinition {}),
                first_magnitude: horizon_lib::Magnitude::Min,
                second_magnitude: horizon_lib::Magnitude::Min,
                machine_definition: horizon_lib::MachineDefinition::Metal(
                    horizon_lib::Metal_Data {
                        architecture: horizon_lib::Architecture::X86_64,
                        hardware: horizon_lib::Hardware {
                            integer: 1,
                            model_name_option: None,
                            first_integer_option: None,
                            second_integer_option: None,
                            location_option: None,
                            hardware_part_vector: vec![],
                            processor_family_option: None,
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
                        first_interface: horizon_lib::Interface("enp1s0".into()),
                        second_interface: horizon_lib::Interface("wlp2s0".into()),
                        wlan_band: horizon_lib::WlanBand::FiveG,
                        integer: 36,
                        wlan_standard: horizon_lib::WlanStandard::Wifi6,
                        secret_reference_option: Some(horizon_lib::SecretReference {
                            secret_name: horizon_lib::SecretName("router-wifi-password".into()),
                        }),
                        backup_wireless_option: None,
                        country_code: horizon_lib::CountryCode("MX".into()),
                    }),
                },
                node_keys: horizon_lib::NodeKeys {
                    ssh_pub_key: horizon_lib::SshPubKey("ssh-ed25519 AAAAfixture".into()),
                    nix_pub_key_option: None,
                    yggdrasil_key_option: None,
                },
                boolean_option: None,
                capabilities: horizon_lib::Capabilities(vec![
                    horizon_lib::NodeCapability::OpenCodeTesting(horizon_lib::UserName(
                        "li".into(),
                    )),
                    horizon_lib::NodeCapability::Router(horizon_lib::NoSettings {}),
                    horizon_lib::NodeCapability::TailnetController(
                        horizon_lib::TailnetController_Data {
                            certificate_authority_option: Some(horizon_lib::CertificateAuthority(
                                "-----BEGIN CERTIFICATE-----fixture".into(),
                            )),
                            tls_certificate_reference: horizon_lib::TlsCertificateReference {
                                secret_name: horizon_lib::SecretName(
                                    "headscale-tls-certificate".into(),
                                ),
                            },
                            tls_key_reference: horizon_lib::TlsKeyReference {
                                secret_name: horizon_lib::SecretName("headscale-tls-key".into()),
                            },
                        },
                    ),
                    horizon_lib::NodeCapability::TailnetClient(horizon_lib::SecretReference {
                        secret_name: horizon_lib::SecretName("tailnet-preauth-key".into()),
                    }),
                    horizon_lib::NodeCapability::UsbDownlink(horizon_lib::UsbDownlink_Data {
                        ipv4_cidr: horizon_lib::Ipv4Cidr("10.47.0.1/24".into()),
                    }),
                ]),
                fixed_location_option: Some(horizon_lib::FixedLocation {
                    first_decimal: Decimal::try_from(19.4326).expect("finite latitude"),
                    second_decimal: Decimal::try_from(-99.1332).expect("finite longitude"),
                    third_decimal: Decimal::try_from(2_240.0).expect("finite altitude"),
                    fourth_decimal: Decimal::try_from(3.5).expect("finite accuracy"),
                }),
            }]),
            domain_configuration: horizon_lib::DomainConfiguration {
                string: "internal.invalid".into(),
                domain_name_vector: vec![],
            },
        },
        hardware_library: horizon_lib::HardwareLibrary {
            model_identity_vector: vec![],
            hardware_rule_vector: vec![],
        },
        cluster_definition: horizon_lib::ClusterDefinition {
            cluster_name: horizon_lib::ClusterName("production.eu".into()),
            cluster_nodes: horizon_lib::ClusterNodes(vec![]),
            generic_node_names: horizon_lib::GenericNodeNames(vec![horizon_lib::NodeName(
                "opencode-test".into(),
            )]),
            users: horizon_lib::Users(vec![]),
            domains: horizon_lib::Domains(vec![]),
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
    let received = Signal::<Input>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore query"), query);

    let response = failed_deployment_response();
    let sent = response.signalize().expect("signalize response");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore response"), response);
}

#[test]
fn retirement_action_and_terminal_reasons_cross_fresh_peer_bytes() {
    let response = retirement_deployment_response();
    let sent = response.signalize().expect("signalize retirement records");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(
        received.restore().expect("restore retirement records"),
        response
    );
}

#[test]
fn configure_query_and_desired_state_receipt_cross_fresh_peer_bytes() {
    let query = Input::Configure(configuration());
    let sent = query.signalize().expect("signalize Configure query");
    let received = Signal::<Input>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore Configure query"), query);

    let response = Output::Configured(ConfigurationReceipt {
        lojix_nexus_configuration: configuration(),
        meta_configure_occurred: MetaConfigureOccurred(false),
    });
    let sent = response.signalize().expect("signalize receipt");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore receipt"), response);
}

#[cfg(feature = "datom")]
fn assert_horizon_definition_crosses_archive_and_datom(definition: horizon_lib::HorizonDefinition) {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    use signal_lojix::{FlakeAttribute, FlakeReference, NixSystem};

    let query = Input::Configure(LojixNexusConfiguration {
        test_defaults_choice: TestDefaultsChoice::TestDefaults(signal_lojix::TestDefaults {
            cluster_name: ClusterName("production.eu".into()),
            node_name: NodeName("opencode-test".into()),
            test_mode: signal_lojix::TestMode::Hermetic,
            flake_reference: FlakeReference("github:LiGoldragon/CriomOS".into()),
            nix_system: NixSystem("x86_64-linux".into()),
            deployment_output_selector: signal_lojix::DeploymentOutputSelector {
                flake_attribute: FlakeAttribute("checks.x86_64-linux.contract".into()),
            },
            horizon_definition_option: Some(definition),
        }),
        ..configuration()
    });
    let sent = query.signalize().expect("signalize Gold definition");
    let received = Signal::<Input>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore Gold definition"), query);
    let rendered = query.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Input>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore Gold definition from Datom");
    assert_eq!(restored, query);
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
    definition.cluster_definition.users = horizon_lib::Users(vec![horizon_lib::UserDefinition {
        user_name: horizon_lib::UserName("li".into()),
        user_role: horizon_lib::UserRole::Code,
        magnitude: horizon_lib::Magnitude::Max,
        keyboard: horizon_lib::Keyboard::Colemak,
        style: horizon_lib::Style::Emacs,
        github_id_option: Some(horizon_lib::GithubId("li".into())),
        boolean_option: Some(true),
        user_pub_key_vector: vec![horizon_lib::UserPubKey {
            node_name: horizon_lib::NodeName("opencode-test".into()),
            ssh_pub_key: horizon_lib::SshPubKey("AAAAuser".into()),
            keygrip: horizon_lib::Keygrip("keygrip".into()),
            user_capability_vector: vec![
                horizon_lib::UserCapability::AgentStack,
                horizon_lib::UserCapability::StableCodex,
            ],
        }],
        editor_option: Some(horizon_lib::Editor::Emacs),
        text_size_option: Some(horizon_lib::TextSize::Large),
        synchronization_vector: Vec::new(),
    }]);
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn a_git_server_capability_crosses_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .push(horizon_lib::NodeCapability::GitServer(
            horizon_lib::NoSettings {},
        ));
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn wired_repair_capabilities_cross_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .extend([
            horizon_lib::NodeCapability::RouterUsbParentPowerOn(vec![
                horizon_lib::RouterUsbParentPowerIdentity {
                    pci_controller_address: horizon_lib::PciControllerAddress(
                        "0000:c7:00.0".into(),
                    ),
                    integer: 2,
                    usb_vendor_id: horizon_lib::UsbVendorId("0b95".into()),
                    usb_product_id: horizon_lib::UsbProductId("1790".into()),
                    usb_device_revision: horizon_lib::UsbDeviceRevision("0200".into()),
                    usb_serial_number: horizon_lib::UsbSerialNumber("00000000009525".into()),
                },
            ]),
            horizon_lib::NodeCapability::PreferredWiredInternet(horizon_lib::Interface(
                "enp0s31f6".into(),
            )),
        ]);
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn headroom_in_test_defaults_crosses_archive_and_datom() {
    let mut definition = gold_horizon_definition();
    definition.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .push(horizon_lib::NodeCapability::Headroom(
            horizon_lib::Headroom {
                low_watermark: horizon_lib::LowWatermark(horizon_lib::Gibibytes(8)),
                high_watermark: horizon_lib::HighWatermark(horizon_lib::Gibibytes(21)),
            },
        ));
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

/// A system closure's home-activations.datom (j24k): each Home it embeds,
/// in order, as its user, the system unit that activates it, and the Home
/// generation that unit activates. CriomOS writes it in user-name order, and
/// `[]` when the system embeds no Home (afpa).
#[cfg(feature = "datom")]
#[test]
fn a_closures_home_activations_read_from_their_datom_in_order() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    use signal_lojix::{ClosurePath, HomeActivation, HomeActivations, SystemdUnitName, UserName};

    let budget = || Budget {
        remaining: 4_096,
        reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
        depth: 0,
        maximum_depth: 256,
    };
    let home = |user: &str, generation: &str| HomeActivation {
        user_name: UserName(user.into()),
        systemd_unit_name: SystemdUnitName(format!("home-manager-{user}.service")),
        closure_path: ClosurePath(generation.into()),
    };
    let text = "[ { li home-manager-li.service /nix/store/0f3n9cr9s0a6ih7mgw5n8a9vb8rh2r9z-home-manager-generation } { bird home-manager-bird.service /nix/store/9z8y7x6w5v4u3t2s1r0q9p8o7n6m5l4k-home-manager-generation } ]";
    let activations = Potential::<HomeActivations>::from(text.to_owned())
        .actualize(&mut budget())
        .expect("read the closure's home activations");
    assert_eq!(
        activations,
        HomeActivations(vec![
            home(
                "li",
                "/nix/store/0f3n9cr9s0a6ih7mgw5n8a9vb8rh2r9z-home-manager-generation"
            ),
            home(
                "bird",
                "/nix/store/9z8y7x6w5v4u3t2s1r0q9p8o7n6m5l4k-home-manager-generation"
            ),
        ])
    );

    let rendered = activations
        .clone()
        .datomize(vec![])
        .protosize()
        .textualize();
    let restored = Potential::<HomeActivations>::from(rendered)
        .actualize(&mut budget())
        .expect("read the rendered home activations back");
    assert_eq!(restored, activations);

    // A system with no Home writes an empty vector.
    let none = Potential::<HomeActivations>::from("[]".to_owned())
        .actualize(&mut budget())
        .expect("read a closure that embeds no Home");
    assert_eq!(none, HomeActivations(Vec::new()));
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

    let mut pending = Potential::<Input>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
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
    let mut pending = Potential::<Output>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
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
    let mut pending = Potential::<Output>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore retirement Datom response");
    assert_eq!(restored, retirement_response);
}

/// Durable retirement uses the same deployment record and terminal family;
/// its typed action carries the fact that no activation or flake occurred.
fn retirement_deployment_response() -> Output {
    use signal_lojix::{
        ActivationEffect, AdmissionMarker, CommitSequence, DatabaseMarker, DeploymentEnvironment,
        DeploymentIdentifier, DeploymentLifecycle, DeploymentRecord, DeploymentRequestIdentity,
        DeploymentTerminal, DeploymentTerminalReason, GenerationArtifact, GenerationIdentifier,
        GenerationListing, RequestedDeploymentAction, SourceRevisionPolicy, StateDigest,
        TerminalMarker, UserName,
    };

    let marker = DatabaseMarker {
        commit_sequence: CommitSequence(53),
        state_digest: StateDigest(97),
    };
    let admission_marker = AdmissionMarker {
        commit_sequence: CommitSequence(53),
        state_digest: StateDigest(97),
    };
    let terminal_marker = TerminalMarker {
        commit_sequence: CommitSequence(53),
        state_digest: StateDigest(97),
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
                deployment_identifier: DeploymentIdentifier(deployment_identifier),
                generation_identifier: GenerationIdentifier(deployment_identifier + 100),
                deployment_request_identity: DeploymentRequestIdentity {
                    deployment_environment: DeploymentEnvironment::UserEnvironment(UserName(
                        "ada".into(),
                    )),
                    cluster_name: ClusterName("fixture-cluster".into()),
                    node_name: NodeName("fixture-node".into()),
                    generation_artifact: GenerationArtifact::UserEnvironment,
                    requested_deployment_action:
                        RequestedDeploymentAction::UserEnvironmentRetirement,
                    activation_effect: ActivationEffect::UserEnvironmentRetirement,
                    source_revision_policy: SourceRevisionPolicy::NoFlakeSource,
                    immutable_revision_option: None,
                },
                admission_marker_option: Some(admission_marker.clone()),
                deployment_lifecycle: lifecycle,
                terminal_marker_option: Some(terminal_marker.clone()),
                deployment_terminal_option: Some(terminal),
            },
        )
        .collect();
    Output::GenerationsQueried(GenerationListing {
        generation_vector: vec![],
        deployment_record_vector: records,
        deployment_homes_vector: vec![],
        database_marker: marker,
    })
}

/// A terminal deployment record whose failure carries the evidence a retry
/// needs: the command that failed, its exit code, and the bounded detail it
/// printed. This is the falsifiable specification of the failure surface.
fn failed_deployment_response() -> Output {
    use signal_lojix::{
        ActivationEffect, AdmissionMarker, CommandArgument, CommandProgram, CommitSequence,
        DatabaseMarker, DeploymentEnvironment, DeploymentFailure, DeploymentFailureStage,
        DeploymentIdentifier, DeploymentLifecycle, DeploymentRecord, DeploymentRequestIdentity,
        DeploymentTerminal, DeploymentTerminalReason, DetailTruncated, ExitCode, FailedCommand,
        FailureDetail, FailureEvidence, GenerationArtifact, GenerationIdentifier,
        GenerationListing, RequestedDeploymentAction, SourceRevisionPolicy, StateDigest,
        TerminalMarker, UserEnvironmentAction, UserName,
    };
    let marker = DatabaseMarker {
        commit_sequence: CommitSequence(9),
        state_digest: StateDigest(17),
    };
    let admission_marker = AdmissionMarker {
        commit_sequence: CommitSequence(9),
        state_digest: StateDigest(17),
    };
    let terminal_marker = TerminalMarker {
        commit_sequence: CommitSequence(9),
        state_digest: StateDigest(17),
    };
    Output::GenerationsQueried(GenerationListing {
        generation_vector: vec![],
        deployment_record_vector: vec![DeploymentRecord {
            deployment_identifier: DeploymentIdentifier(190),
            generation_identifier: GenerationIdentifier(41),
            deployment_request_identity: DeploymentRequestIdentity {
                deployment_environment: DeploymentEnvironment::UserEnvironment(UserName("li".into())),
                cluster_name: ClusterName("goldragon".into()),
                node_name: NodeName("ouranos".into()),
                generation_artifact: GenerationArtifact::UserEnvironment,
                requested_deployment_action: RequestedDeploymentAction::UserEnvironment(
                    UserEnvironmentAction::ActivateNow,
                ),
                activation_effect: ActivationEffect::LiveActivation,
                source_revision_policy: SourceRevisionPolicy::RequireImmutable,
                immutable_revision_option: None,
            },
            admission_marker_option: Some(admission_marker.clone()),
            deployment_lifecycle: DeploymentLifecycle::Failed,
            terminal_marker_option: Some(terminal_marker.clone()),
            deployment_terminal_option: Some(DeploymentTerminal::Failed(DeploymentFailure {
                deployment_failure_stage: DeploymentFailureStage::Activate,
                deployment_terminal_reason: DeploymentTerminalReason::ActivationFailed,
                failure_evidence_option: Some(FailureEvidence {
                    failed_command_option: Some(FailedCommand {
                        command_program: CommandProgram("ssh".into()),
                        command_argument_vector: vec![
                            CommandArgument("li@ouranos".into()),
                            CommandArgument("nix-env --profile /nix/var/nix/profiles/per-user/li/home-manager --set /nix/store/x-home".into()),
                        ],
                        exit_code_option: Some(ExitCode(1)),
                    }),
                    failure_detail: FailureDetail("Activating vscodium: managed extensions inconsistent".into()),
                    detail_truncated: DetailTruncated(false),
                }),
            })),
        }],
        deployment_homes_vector: vec![],
        database_marker: marker,
    })
}

/// A closure copy that failed. `nix copy` engages no builder, so the copy
/// stage names itself rather than borrowing `BuilderUnreachable`. This example
/// is the falsifiable specification of that reason's place on the wire.
fn failed_closure_copy_response() -> Output {
    use signal_lojix::{
        ActivationEffect, AdmissionMarker, CommandArgument, CommandProgram, CommitSequence,
        DatabaseMarker, DeploymentEnvironment, DeploymentFailure, DeploymentFailureStage,
        DeploymentIdentifier, DeploymentLifecycle, DeploymentRecord, DeploymentRequestIdentity,
        DeploymentTerminal, DeploymentTerminalReason, DetailTruncated, ExitCode, FailedCommand,
        FailureDetail, FailureEvidence, GenerationArtifact, GenerationIdentifier,
        GenerationListing, HostDeployAction, RequestedDeploymentAction, SourceRevisionPolicy,
        StateDigest, TerminalMarker,
    };
    let marker = DatabaseMarker {
        commit_sequence: CommitSequence(31),
        state_digest: StateDigest(44),
    };
    let admission_marker = AdmissionMarker {
        commit_sequence: CommitSequence(31),
        state_digest: StateDigest(44),
    };
    let terminal_marker = TerminalMarker {
        commit_sequence: CommitSequence(31),
        state_digest: StateDigest(44),
    };
    Output::GenerationsQueried(GenerationListing {
        generation_vector: vec![],
        deployment_record_vector: vec![DeploymentRecord {
            deployment_identifier: DeploymentIdentifier(212),
            generation_identifier: GenerationIdentifier(57),
            deployment_request_identity: DeploymentRequestIdentity {
                deployment_environment: DeploymentEnvironment::HostEnvironment,
                cluster_name: ClusterName("goldragon".into()),
                node_name: NodeName("ouranos".into()),
                generation_artifact: GenerationArtifact::CompleteHost,
                requested_deployment_action: RequestedDeploymentAction::Host(
                    HostDeployAction::ActivateNow,
                ),
                activation_effect: ActivationEffect::LiveActivation,
                source_revision_policy: SourceRevisionPolicy::RequireImmutable,
                immutable_revision_option: None,
            },
            admission_marker_option: Some(admission_marker.clone()),
            deployment_lifecycle: DeploymentLifecycle::Failed,
            terminal_marker_option: Some(terminal_marker.clone()),
            deployment_terminal_option: Some(DeploymentTerminal::Failed(DeploymentFailure {
                deployment_failure_stage: DeploymentFailureStage::CopyClosure,
                deployment_terminal_reason: DeploymentTerminalReason::ClosureCopyFailed,
                failure_evidence_option: Some(FailureEvidence {
                    failed_command_option: Some(FailedCommand {
                        command_program: CommandProgram("nix".into()),
                        command_argument_vector: vec![
                            CommandArgument("copy".into()),
                            CommandArgument("--substitute-on-destination".into()),
                            CommandArgument("--to".into()),
                            CommandArgument("ssh-ng://root@ouranos".into()),
                            CommandArgument("/nix/store/x-nixos-system".into()),
                        ],
                        exit_code_option: Some(ExitCode(1)),
                    }),
                    failure_detail: FailureDetail(
                        "error: cannot open connection to remote store".into(),
                    ),
                    detail_truncated: DetailTruncated(false),
                }),
            })),
        }],
        deployment_homes_vector: vec![],
        database_marker: marker,
    })
}

#[test]
fn a_failed_closure_copy_crosses_peer_bytes_naming_its_own_stage() {
    let response = failed_closure_copy_response();
    let sent = response.signalize().expect("signalize copy failure");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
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
    let mut pending = Potential::<Output>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore datom copy failure");
    assert_eq!(restored, response);
}

/// One committed phase event as a deployment watch writes it: the terminal
/// event of a deployment that succeeded, carrying its revision and terminal.
fn observed_phase_event_response() -> Output {
    use signal_lojix::{
        ClusterName, CommitSequence, DeploymentIdentifier, DeploymentPhase, DeploymentPhaseEvent,
        DeploymentTerminal, EventLogPosition, GenerationIdentifier, ImmutableRevision, NodeName,
        StateDigest, TransitionMarker,
    };
    Output::DeploymentPhaseObserved(DeploymentPhaseEvent {
        deployment_identifier: DeploymentIdentifier(190),
        generation_identifier: GenerationIdentifier(41),
        cluster_name: ClusterName("goldragon".into()),
        node_name: NodeName("ouranos".into()),
        deployment_phase: DeploymentPhase::Completed,
        event_log_position: EventLogPosition(7),
        transition_marker: TransitionMarker {
            commit_sequence: CommitSequence(12),
            state_digest: StateDigest(33),
        },
        immutable_revision_option: Some(ImmutableRevision(
            "0123456789abcdef0123456789abcdef01234567".into(),
        )),
        deployment_terminal_option: Some(DeploymentTerminal::Succeeded),
    })
}

#[test]
fn an_observed_phase_event_crosses_peer_bytes() {
    let response = observed_phase_event_response();
    let sent = response
        .signalize()
        .expect("signalize observed phase event");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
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
    let mut pending = Potential::<Output>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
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
    definition.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .extend([
            horizon_lib::NodeCapability::MemoryCeiling(horizon_lib::MemoryCeiling {
                user_share: horizon_lib::UserShare(horizon_lib::Percent(60)),
                system_share: horizon_lib::SystemShare(horizon_lib::Percent(20)),
            }),
            horizon_lib::NodeCapability::BatteryCare(horizon_lib::BatteryCare {
                resume: horizon_lib::Resume(horizon_lib::Percent(75)),
                limit: horizon_lib::Limit(horizon_lib::Percent(80)),
                full_every: horizon_lib::FullEvery(horizon_lib::Days(30)),
            }),
            horizon_lib::NodeCapability::MediaCenter(horizon_lib::MediaCenter {
                media_center_startup: horizon_lib::MediaCenterStartup::ByHand,
            }),
        ]);
    for user in &mut definition.cluster_definition.users.0 {
        for key in &mut user.user_pub_key_vector {
            key.user_capability_vector
                .push(horizon_lib::UserCapability::NexusDevelopment);
        }
    }
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
fn marker_record() -> signal_lojix::DeploymentRecord {
    use signal_lojix::{
        ActivationEffect, AdmissionMarker, CommitSequence, DeploymentEnvironment,
        DeploymentIdentifier, DeploymentLifecycle, DeploymentRecord, DeploymentRequestIdentity,
        DeploymentTerminal, GenerationArtifact, GenerationIdentifier, RequestedDeploymentAction,
        SourceRevisionPolicy, StateDigest, TerminalMarker,
    };

    DeploymentRecord {
        deployment_identifier: DeploymentIdentifier(3),
        generation_identifier: GenerationIdentifier(4),
        deployment_request_identity: DeploymentRequestIdentity {
            deployment_environment: DeploymentEnvironment::HostEnvironment,
            cluster_name: ClusterName("goldragon".into()),
            node_name: NodeName("ouranos".into()),
            generation_artifact: GenerationArtifact::CompleteHost,
            requested_deployment_action: RequestedDeploymentAction::Host(
                signal_lojix::HostDeployAction::ActivateNow,
            ),
            activation_effect: ActivationEffect::LiveActivation,
            source_revision_policy: SourceRevisionPolicy::NoFlakeSource,
            immutable_revision_option: None,
        },
        admission_marker_option: Some(AdmissionMarker {
            commit_sequence: CommitSequence(5),
            state_digest: StateDigest(7),
        }),
        deployment_lifecycle: DeploymentLifecycle::Completed,
        terminal_marker_option: Some(TerminalMarker {
            commit_sequence: CommitSequence(9),
            state_digest: StateDigest(4),
        }),
        deployment_terminal_option: Some(DeploymentTerminal::Succeeded),
    }
}

/// The three markers are distinct types, and each reads and prints as the one
/// shared `DatabaseMarker` did: `{ 5 7 }`, inside its record as `Some.{ 5 7 }`.
#[cfg(feature = "datom")]
#[test]
fn a_marker_reads_and_prints_as_before() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    use signal_lojix::{
        AdmissionMarker, CommitSequence, DatabaseMarker, DeploymentRecord, StateDigest,
        TerminalMarker, TransitionMarker,
    };

    let budget = || Budget {
        remaining: 4_096,
        reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
        depth: 0,
        maximum_depth: 256,
    };
    let database = DatabaseMarker {
        commit_sequence: CommitSequence(5),
        state_digest: StateDigest(7),
    };
    let database_text = database.datomize(vec![]).protosize().textualize();
    assert_eq!(database_text, "{ 5 7 }");
    for text in [
        AdmissionMarker {
            commit_sequence: CommitSequence(5),
            state_digest: StateDigest(7),
        }
        .datomize(vec![])
        .protosize()
        .textualize(),
        TransitionMarker {
            commit_sequence: CommitSequence(5),
            state_digest: StateDigest(7),
        }
        .datomize(vec![])
        .protosize()
        .textualize(),
        TerminalMarker {
            commit_sequence: CommitSequence(5),
            state_digest: StateDigest(7),
        }
        .datomize(vec![])
        .protosize()
        .textualize(),
    ] {
        assert_eq!(text, database_text);
    }
    let admission = Potential::<AdmissionMarker>::from("{ 5 7 }".to_string())
        .actualize(&mut budget())
        .expect("read an admission marker from its old text");
    assert_eq!(admission.commit_sequence, CommitSequence(5));
    assert_eq!(admission.state_digest, StateDigest(7));
    let transition = Potential::<TransitionMarker>::from("{ 5 7 }".to_string())
        .actualize(&mut budget())
        .expect("read a transition marker from its old text");
    assert_eq!(transition.commit_sequence, CommitSequence(5));
    let terminal = Potential::<TerminalMarker>::from("{ 5 7 }".to_string())
        .actualize(&mut budget())
        .expect("read a terminal marker from its old text");
    assert_eq!(terminal.state_digest, StateDigest(7));

    let record = marker_record();
    let rendered = record.clone().datomize(vec![]).protosize().textualize();
    assert_eq!(
        rendered,
        "{ 3\n  4\n  { HostEnvironment\n    goldragon\n    ouranos\n    CompleteHost\n    Host.ActivateNow\n    LiveActivation\n    NoFlakeSource\n    None }\n  Some.{ 5 7 }\n  Completed\n  Some.{ 9 4 }\n  Some.Succeeded }"
    );
    let restored = Potential::<DeploymentRecord>::from(rendered)
        .actualize(&mut budget())
        .expect("read the record with its markers");
    assert_eq!(restored, record);
    let written_before = "{ 3 4 { HostEnvironment goldragon ouranos CompleteHost Host.ActivateNow LiveActivation NoFlakeSource None } Some.{ 5 7 } Completed Some.{ 9 4 } Some.Succeeded }";
    let restored = Potential::<DeploymentRecord>::from(written_before.to_string())
        .actualize(&mut budget())
        .expect("read the record as it was written before");
    assert_eq!(restored, record);
}

fn failed_deployment_record() -> signal_lojix::DeploymentRecord {
    let Output::GenerationsQueried(listing) = failed_deployment_response() else {
        unreachable!("the fixture is a queried generation listing")
    };
    listing
        .deployment_record_vector
        .into_iter()
        .next()
        .expect("the fixture has one deployment record")
}

#[test]
fn distinct_record_markers_preserve_the_archived_old_alias_layout() {
    use signal_lojix::{
        DatabaseMarker, DeploymentIdentifier, DeploymentLifecycle, DeploymentRecord,
        DeploymentRequestIdentity, DeploymentTerminal, GenerationIdentifier,
    };

    // Before 0.14 these two positions were aliases of DatabaseMarker. This
    // holder is the old DeploymentRecord layout, not a fresh marker alone.
    #[derive(rkyv::Archive, rkyv::Serialize)]
    struct AliasMarkerDeploymentRecord {
        deployment_identifier: DeploymentIdentifier,
        generation_identifier: GenerationIdentifier,
        deployment_request_identity: DeploymentRequestIdentity,
        admission_marker_option: Option<DatabaseMarker>,
        deployment_lifecycle: DeploymentLifecycle,
        terminal_marker_option: Option<DatabaseMarker>,
        deployment_terminal_option: Option<DeploymentTerminal>,
    }

    let current: DeploymentRecord = failed_deployment_record();
    let historical = AliasMarkerDeploymentRecord {
        deployment_identifier: current.deployment_identifier,
        generation_identifier: current.generation_identifier,
        deployment_request_identity: current.deployment_request_identity.clone(),
        admission_marker_option: current.admission_marker_option.as_ref().map(|marker| {
            DatabaseMarker {
                commit_sequence: marker.commit_sequence,
                state_digest: marker.state_digest,
            }
        }),
        deployment_lifecycle: current.deployment_lifecycle.clone(),
        terminal_marker_option: current.terminal_marker_option.as_ref().map(|marker| {
            DatabaseMarker {
                commit_sequence: marker.commit_sequence,
                state_digest: marker.state_digest,
            }
        }),
        deployment_terminal_option: current.deployment_terminal_option.clone(),
    };
    type ArchiveError = rkyv::rancor::Error;
    let old_bytes = rkyv::to_bytes::<ArchiveError>(&historical).expect("archive old alias holder");
    let new_bytes =
        rkyv::to_bytes::<ArchiveError>(&current).expect("archive distinct-marker holder");
    assert_eq!(new_bytes.as_slice(), old_bytes.as_slice());
}

#[test]
fn each_query_variation_is_an_input_of_its_own_and_crosses_peer_bytes() {
    use signal_lojix::{DeploymentLookup, EventLogRange, GenerationLookup, TestRunLookup};

    for query in [
        node_selection(),
        Input::QueryGenerations(GenerationSelection::ByDeployment(DeploymentLookup {
            deployment_identifier: signal_lojix::DeploymentIdentifier(13),
        })),
        Input::QueryGenerations(GenerationSelection::ByGeneration(GenerationLookup {
            generation_identifier: signal_lojix::GenerationIdentifier(42),
        })),
        Input::QueryTestRuns(TestRunLookup {
            cluster_name: ClusterName("goldragon".into()),
            node_name: NodeName("ouranos".into()),
            test_run_identifier_option: None,
        }),
        Input::QueryEventLog(EventLogRange {
            first_event_log_position: signal_lojix::EventLogPosition(0),
            second_event_log_position: signal_lojix::EventLogPosition(18),
        }),
    ] {
        let sent = query.signalize().expect("signalize query variation");
        let received = Signal::<Input>::from(sent.bytes().to_vec());
        assert_eq!(received.restore().expect("restore query variation"), query);
    }
}

fn unreadable_store_rejection() -> Output {
    use signal_lojix::{DatabaseMarker, QueryRejectionReason, RejectedQuery};

    Output::QueryRejected(RejectedQuery::Marked(MarkedQueryRejection {
        query_rejection_reason: QueryRejectionReason::StoreUnreadable,
        database_marker: DatabaseMarker {
            commit_sequence: signal_lojix::CommitSequence(9),
            state_digest: signal_lojix::StateDigest(4),
        },
    }))
}

#[test]
fn an_unreadable_store_is_its_own_query_rejection_across_peer_bytes() {
    let response = unreadable_store_rejection();
    let sent = response
        .signalize()
        .expect("signalize unreadable-store rejection");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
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
    let restored = Potential::<Output>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096_usize).unwrap(),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore unreadable-store rejection");
    assert_eq!(restored, response);
}

#[cfg(feature = "datom")]
#[test]
fn configure_carry_hardware_rules_machine_parts_and_installation_resume() {
    let mut definition = gold_horizon_definition();
    let part = horizon_lib::HardwarePart("fixture-board".into());
    let node = &mut definition.horizon_configuration.generic_nodes.0[0];
    let horizon_lib::MachineDefinition::Metal(metal) = &mut node.machine_definition else {
        unreachable!()
    };
    metal.hardware.hardware_part_vector.push(part.clone());
    let processor = horizon_lib::ProcessorFamily("fixture-processor".into());
    metal.hardware.processor_family_option = Some(processor.clone());
    node.node_variant = horizon_lib::NodeVariant::Installation(horizon_lib::Installation {
        bootloader: horizon_lib::Bootloader::Uefi,
        disk_layout_vector: vec![],
        swap_device_vector: vec![],
        resume_target_option: Some(horizon_lib::ResumeTarget {
            device_path: horizon_lib::DevicePath("/dev/fixture".into()),
            resume_offset_option: Some(horizon_lib::ResumeOffset(117)),
        }),
    });
    definition
        .hardware_library
        .hardware_rule_vector
        .push(horizon_lib::HardwareRule {
            hardware_criterion_vector: vec![
                horizon_lib::HardwareCriterion::Part(part),
                horizon_lib::HardwareCriterion::Processor(processor),
            ],
            hardware_fix_vector: vec![horizon_lib::HardwareFix::LoadsUsbStorage],
        });
    assert_horizon_definition_crosses_archive_and_datom(definition);
}

fn unreadable_commit_sequence_rejection() -> Output {
    Output::QueryRejected(signal_lojix::RejectedQuery::CommitSequenceUnreadable)
}

#[test]
fn an_unreadable_commit_sequence_is_its_own_query_rejection_across_peer_bytes() {
    let output = unreadable_commit_sequence_rejection();
    let sent = output
        .signalize()
        .expect("signalize unreadable commit sequence");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(
        received
            .restore()
            .expect("restore unreadable commit sequence"),
        output
    );
}

#[cfg(feature = "datom")]
#[test]
fn an_unreadable_commit_sequence_rejection_carries_no_marker_in_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    let output = unreadable_commit_sequence_rejection();
    let rendered = output.clone().datomize(vec![]).protosize().textualize();
    assert_eq!(rendered.trim(), "QueryRejected.CommitSequenceUnreadable");
    let restored = Potential::<Output>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096_usize).unwrap(),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore unreadable commit sequence");
    assert_eq!(restored, output);
}

fn home_listing() -> Output {
    use signal_lojix::{
        ClosurePath, CommandArgument, CommandProgram, CommitSequence, CurrentHome, DatabaseMarker,
        DeploymentHomes, DeploymentIdentifier, DetailTruncated, ExitCode, FailedCommand,
        FailureDetail, FailureEvidence, GenerationIdentifier, GenerationListing, HomeActivation,
        HomeActivationStage, HomeComparison, HomeFailure, HomeOutcome, HomeReport, StateDigest,
        SystemdUnitName, UserName,
    };

    let home = |user: &str| HomeActivation {
        user_name: UserName(user.into()),
        systemd_unit_name: SystemdUnitName(format!("home-manager-{user}.service")),
        closure_path: ClosurePath(format!("/nix/store/x-{user}-home-manager-generation")),
    };
    Output::GenerationsQueried(GenerationListing {
        generation_vector: vec![],
        deployment_record_vector: vec![],
        deployment_homes_vector: vec![DeploymentHomes {
            deployment_identifier: DeploymentIdentifier(77),
            home_report_vector: vec![
                HomeReport {
                    home_activation: home("li"),
                    home_comparison: HomeComparison::Same,
                    home_outcome_option: Some(HomeOutcome::Activated(GenerationIdentifier(12))),
                },
                HomeReport {
                    home_activation: home("bird"),
                    home_comparison: HomeComparison::Differs(CurrentHome {
                        closure_path_option: Some(ClosurePath(
                            "/nix/store/y-bird-home-manager-generation".into(),
                        )),
                    }),
                    home_outcome_option: Some(HomeOutcome::Failed(HomeFailure {
                        home_activation_stage: HomeActivationStage::UnitStart,
                        failure_evidence: FailureEvidence {
                            failed_command_option: Some(FailedCommand {
                                command_program: CommandProgram("systemctl".into()),
                                command_argument_vector: vec![
                                    CommandArgument("start".into()),
                                    CommandArgument("home-manager-bird.service".into()),
                                ],
                                exit_code_option: Some(ExitCode(1)),
                            }),
                            failure_detail: FailureDetail(
                                "Job for home-manager-bird.service failed".into(),
                            ),
                            detail_truncated: DetailTruncated(false),
                        },
                    })),
                },
                HomeReport {
                    home_activation: home("ada"),
                    home_comparison: HomeComparison::Differs(CurrentHome {
                        closure_path_option: None,
                    }),
                    home_outcome_option: None,
                },
            ],
        }],
        database_marker: DatabaseMarker {
            commit_sequence: CommitSequence(21),
            state_digest: StateDigest(34),
        },
    })
}

#[test]
fn a_listing_carrying_home_reports_crosses_peer_bytes() {
    let response = home_listing();
    let sent = response.signalize().expect("signalize home listing");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore home listing"), response);
}

#[cfg(feature = "datom")]
#[test]
fn a_listing_carrying_home_reports_crosses_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let response = home_listing();
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    for name in ["Same", "Differs", "Activated", "Failed", "UnitStart"] {
        assert!(
            rendered.contains(name),
            "the home reports name {name}: {rendered}"
        );
    }
    let restored = Potential::<Output>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096_usize).unwrap(),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore home listing");
    assert_eq!(restored, response);
}

#[cfg(feature = "datom")]
#[test]
fn each_terminal_reason_reads_and_prints_by_its_own_name() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    use signal_lojix::DeploymentTerminalReason;

    let budget = || Budget {
        remaining: 4_096,
        reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
        depth: 0,
        maximum_depth: 256,
    };
    for (name, reason) in [
        ("BashUnset", DeploymentTerminalReason::BashUnset),
        ("SystemctlUnset", DeploymentTerminalReason::SystemctlUnset),
        ("RunuserUnset", DeploymentTerminalReason::RunuserUnset),
        ("NixEnvUnset", DeploymentTerminalReason::NixEnvUnset),
        (
            "HomeActivationsPathUnset",
            DeploymentTerminalReason::HomeActivationsPathUnset,
        ),
        (
            "HomeActivationFailed",
            DeploymentTerminalReason::HomeActivationFailed,
        ),
        (
            "HomeActivationsUnreadable",
            DeploymentTerminalReason::HomeActivationsUnreadable,
        ),
    ] {
        let read = Potential::<DeploymentTerminalReason>::from(name.to_owned())
            .actualize(&mut budget())
            .expect("read the terminal reason by its name");
        assert_eq!(read, reason);
        let printed = reason.datomize(vec![]).protosize().textualize();
        assert_eq!(printed.trim(), name);
    }
}

#[test]
fn terminal_reasons_keep_their_archived_discriminants() {
    use signal_lojix::DeploymentTerminalReason;

    type ArchiveError = rkyv::rancor::Error;
    let reasons = [
        DeploymentTerminalReason::NodeUnknown,
        DeploymentTerminalReason::FlakeReferenceMalformed,
        DeploymentTerminalReason::ProposalSourceUnreachable,
        DeploymentTerminalReason::DeploymentInFlight,
        DeploymentTerminalReason::InvalidDeploymentRouting,
        DeploymentTerminalReason::UnsupportedDeployAction,
        DeploymentTerminalReason::InternalError,
        DeploymentTerminalReason::ClusterUnknown,
        DeploymentTerminalReason::ActivationFailed,
        DeploymentTerminalReason::BuilderUnreachable,
        DeploymentTerminalReason::SubstituterUnreachable,
        DeploymentTerminalReason::EvaluationFailed,
        DeploymentTerminalReason::BuildFailed,
        DeploymentTerminalReason::ClosureCopyFailed,
        DeploymentTerminalReason::UnknownEnvironment,
        DeploymentTerminalReason::EnvironmentLive,
        DeploymentTerminalReason::EnvironmentPinned,
        DeploymentTerminalReason::EnvironmentRetirementFailed,
        DeploymentTerminalReason::LoginctlUnset,
        DeploymentTerminalReason::SystemdRunUnset,
        DeploymentTerminalReason::BashUnset,
        DeploymentTerminalReason::SystemctlUnset,
        DeploymentTerminalReason::RunuserUnset,
        DeploymentTerminalReason::NixEnvUnset,
        DeploymentTerminalReason::HomeActivationsPathUnset,
        DeploymentTerminalReason::HomeActivationFailed,
        DeploymentTerminalReason::HomeActivationsUnreadable,
    ];
    for (index, reason) in reasons.iter().enumerate() {
        let bytes = rkyv::to_bytes::<ArchiveError>(reason).expect("archive a terminal reason");
        assert_eq!(bytes.as_slice(), [index as u8], "{reason:?} keeps its tag");
    }
    let bash = rkyv::to_bytes::<ArchiveError>(&DeploymentTerminalReason::BashUnset)
        .expect("archive BashUnset");
    assert_eq!(bash.as_slice(), [20]);
    let last = rkyv::to_bytes::<ArchiveError>(&DeploymentTerminalReason::HomeActivationsUnreadable)
        .expect("archive HomeActivationsUnreadable");
    assert_eq!(last.as_slice(), [26]);
}

#[test]
fn a_generation_carrying_its_deployment_environment_crosses_peer_bytes() {
    use signal_lojix::{
        ActivationEffect, ClosurePath, CommitSequence, DatabaseMarker, DeploymentEnvironment,
        DeploymentIdentifier, Generation, GenerationArtifact, GenerationIdentifier,
        GenerationListing, GenerationSlot, StateDigest, UserName,
    };

    let response = Output::GenerationsQueried(GenerationListing {
        generation_vector: vec![Generation {
            generation_identifier: GenerationIdentifier(8),
            deployment_identifier: DeploymentIdentifier(5),
            cluster_name: ClusterName("goldragon".into()),
            node_name: NodeName("ouranos".into()),
            deployment_environment: DeploymentEnvironment::UserEnvironment(UserName("li".into())),
            generation_artifact: GenerationArtifact::UserEnvironment,
            activation_effect: ActivationEffect::LiveActivation,
            generation_slot: GenerationSlot::Current,
            closure_path_option: Some(ClosurePath("/nix/store/x-home-manager-generation".into())),
            immutable_revision_option: None,
        }],
        deployment_record_vector: vec![],
        deployment_homes_vector: vec![],
        database_marker: DatabaseMarker {
            commit_sequence: CommitSequence(3),
            state_digest: StateDigest(6),
        },
    });
    let sent = response.signalize().expect("signalize generation");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore generation"), response);

    #[cfg(feature = "datom")]
    {
        use datom_codec::{Actualizing, Budget, Datomizable, Potential};
        use protos::{Protosizable, ReaderBudget, Textualizable};

        let rendered = response.clone().datomize(vec![]).protosize().textualize();
        assert!(
            rendered.contains("UserEnvironment.li"),
            "the generation names its environment: {rendered}"
        );
        let restored = Potential::<Output>::from(rendered)
            .actualize(&mut Budget {
                remaining: 4_096,
                reader: ReaderBudget::try_from(4_096_usize).unwrap(),
                depth: 0,
                maximum_depth: 256,
            })
            .expect("restore generation");
        assert_eq!(restored, response);
    }
}
