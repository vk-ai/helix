use super::*;

fn base_url() -> String {
    std::env::var("HELIX_BIND")
        .map(|b| format!("http://{b}"))
        .unwrap_or_else(|_| format!("http://{DEFAULT_BIND}"))
}

fn http() -> reqwest::blocking::Client {
    reqwest::blocking::Client::new()
}

pub fn go() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::Init { pack } => {
            let home = HelixHome::resolve()?;
            home.init(&pack)?;
            home.write_pack(&pack)?;
            println!("initialized {}", home.root.display());
            println!("pack={pack}");
        }
        Commands::Status => {
            let url = format!("{}/v1/status", base_url());
            match http().get(&url).send() {
                Ok(res) if res.status().is_success() => {
                    let s: Status = res.json()?;
                    println!("home={}", s.home);
                    println!("bind={}", s.bind);
                    println!("pack={}", s.pack);
                    println!("model={}", s.model);
                    println!("ollama={}", s.ollama);
                    println!("ollama_reachable={}", s.ollama_reachable);
                    println!("version={}", s.version);
                    if let Some(sw) = s.switch {
                        println!("switch={sw}");
                    }
                    if let Some(loom) = s.loom {
                        println!("loom={loom}");
                    }
                }
                Ok(res) => anyhow::bail!("helixd returned {}", res.status()),
                Err(e) => {
                    let home = HelixHome::resolve()?;
                    let pack = home.read_pack().unwrap_or_else(|_| "hearthside".into());
                    println!("home={}", home.root.display());
                    println!("pack={pack}");
                    println!("daemon=unreachable ({e})");
                    println!("hint: start helixd on {}", DEFAULT_BIND);
                }
            }
        }
        Commands::Ask {
            text,
            accept,
            reject,
            edit,
        } => cmd_ask(text, accept, reject, edit)?,
        Commands::Charter { cmd } => cmd_charter(cmd)?,
        Commands::Pref { cmd } => cmd_pref(cmd)?,
        Commands::Secrets { cmd } => cmd_secrets(cmd)?,
        Commands::Grant { cmd } => cmd_grant(cmd)?,
        Commands::Token { cmd } => cmd_token(cmd)?,
        Commands::Hands { cmd } => cmd_hands(cmd)?,
        Commands::Atlas { cmd } => cmd_atlas(cmd)?,
        Commands::Plot { cmd } => cmd_plot(cmd)?,
        Commands::Files { cmd } => cmd_files(cmd)?,
        Commands::Mail { cmd } => cmd_mail(cmd)?,
        Commands::Browser { cmd } => browser::run(cmd)?,
        Commands::Apprentice { cmd } => apprentice::run(cmd)?,
    }
    Ok(())
}

fn cmd_ask(text: String, accept: bool, reject: bool, edit: Option<String>) -> anyhow::Result<()> {
    let url = format!("{}/v1/ask", base_url());
    let res = http()
        .post(&url)
        .json(&AskRequest { text: text.clone() })
        .send();
    match res {
        Ok(res) if res.status().is_success() => {
            let body: AskResponse = res.json()?;
            println!("{}", body.reply);
            if !body.model_used {
                eprintln!("(model not used; charter + memory context only)");
            }
            let verdict = if accept {
                Some("accept")
            } else if reject {
                Some("reject")
            } else if edit.is_some() {
                Some("edit")
            } else {
                None
            };
            if let Some(v) = verdict {
                let home = HelixHome::resolve()?;
                let ep = home.write_episode(&text, &body.reply, v, edit.as_deref())?;
                eprintln!("episode {} recorded ({v})", ep.id);
            }
        }
        Ok(res) => {
            let status = res.status();
            let t = res.text().unwrap_or_default();
            anyhow::bail!("helixd {status}: {t}");
        }
        Err(e) => {
            let home = HelixHome::resolve()?;
            let pack = home.read_pack().unwrap_or_else(|_| "hearthside".into());
            let charter = Charter::builtin(&pack)?;
            let prefs = home
                .prefs_context(PREFS_CONTEXT_CHAR_CAP)
                .unwrap_or_default();
            let retrieved = home.retrieve_context(&text).unwrap_or_default();
            println!("Charter ({pack}): {}", charter.summary);
            if !prefs.is_empty() {
                println!("\n{prefs}");
            }
            if !retrieved.is_empty() {
                println!("Memory:\n{retrieved}");
            }
            println!("\n(daemon unreachable: {e})");
            println!("User: {text}");
        }
    }
    Ok(())
}

fn cmd_charter(cmd: CharterCmd) -> anyhow::Result<()> {
    match cmd {
        CharterCmd::Show => {
            let home = HelixHome::resolve()?;
            let pack = home.read_pack()?;
            let c = Charter::builtin(&pack)?;
            println!("pack={}", c.pack);
            println!("summary={}", c.summary);
            println!("allow_local_model={}", c.allow_local_model);
            println!("allow_cloud_model={}", c.allow_cloud_model);
            println!("allow_network_adapters={}", c.allow_network_adapters);
            println!("allow_shell={}", c.allow_shell);
            println!("writes_require_ask={}", c.writes_require_ask);
        }
        CharterCmd::Set { pack } => {
            let _ = Charter::builtin(&pack)?;
            let home = HelixHome::resolve()?;
            home.write_pack(&pack)?;
            println!("pack={pack}");
        }
    }
    Ok(())
}

fn cmd_pref(cmd: PrefCmd) -> anyhow::Result<()> {
    let home = HelixHome::resolve()?;
    match cmd {
        PrefCmd::Add { name, body } => {
            home.pref_add(&name, &body)?;
            println!("pref {name} saved");
        }
        PrefCmd::List => {
            for (name, body) in home.pref_list()? {
                println!("{name}: {}", body.trim());
            }
        }
        PrefCmd::Delete { name } => {
            home.pref_delete(&name)?;
            println!("pref {name} deleted");
        }
    }
    Ok(())
}

fn cmd_secrets(cmd: SecretsCmd) -> anyhow::Result<()> {
    let home = HelixHome::resolve()?;
    let rel = Reliquary::open(home)?;
    match cmd {
        SecretsCmd::List => {
            for m in rel.list()? {
                println!(
                    "{}  backend={:?}  ref={}  created={}",
                    m.name, m.backend, m.ref_id, m.created_at
                );
            }
        }
        SecretsCmd::Add {
            name,
            value,
            keychain,
        } => {
            let val = if let Some(v) = value {
                v
            } else {
                let mut buf = String::new();
                io::stdin().read_to_string(&mut buf)?;
                buf.trim_end_matches('\n').to_string()
            };
            let meta = rel.add(&name, &val, keychain)?;
            println!(
                "added {} (backend={:?}, ref={})",
                meta.name, meta.backend, meta.ref_id
            );
        }
        SecretsCmd::Revoke { name } => {
            rel.revoke(&name)?;
            println!("revoked {name}");
        }
    }
    Ok(())
}

fn cmd_grant(cmd: GrantCmd) -> anyhow::Result<()> {
    match cmd {
        GrantCmd::List => {
            let url = format!("{}/v1/grants", base_url());
            let res = http().get(&url).send()?;
            let body: GrantListResponse = res.error_for_status()?.json()?;
            for g in body.grants {
                println!("{}  {:?}  {}  {}", g.id, g.status, g.action, g.summary);
            }
        }
        GrantCmd::Request {
            action,
            summary,
            requester,
        } => {
            let url = format!("{}/v1/grants", base_url());
            let res = http()
                .post(&url)
                .json(&CreateGrantRequest {
                    action,
                    summary,
                    requester,
                })
                .send()?;
            let g: helix_protocol::Grant = res.error_for_status()?.json()?;
            println!("{}  pending  {}  {}", g.id, g.action, g.summary);
        }
        GrantCmd::AllowOnce { id } => decide_grant(&id, GrantDecision::AllowOnce)?,
        GrantCmd::AllowTask { id } => decide_grant(&id, GrantDecision::AllowTask)?,
        GrantCmd::Deny { id } => decide_grant(&id, GrantDecision::Deny)?,
    }
    Ok(())
}

fn cmd_token(cmd: TokenCmd) -> anyhow::Result<()> {
    match cmd {
        TokenCmd::Issue { rights, ttl } => {
            let rights_vec = rights
                .map(|s| {
                    s.split(',')
                        .map(|r| r.trim().to_string())
                        .filter(|r| !r.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let req = IssueTokenRequest {
                rights: rights_vec,
                ttl_secs: ttl,
            };
            let url = format!("{}/v1/tokens", base_url());
            let res = http().post(&url).json(&req).send()?;
            let token: serde_json::Value = res.error_for_status()?.json()?;
            println!("{}", serde_json::to_string_pretty(&token)?);
        }
        TokenCmd::Attenuate { token, keep, ttl } => {
            let token_val: serde_json::Value = serde_json::from_str(&token)
                .map_err(|e| anyhow::anyhow!("token is not valid JSON: {e}"))?;
            let keep_vec: Vec<String> = keep
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let req = AttenuateTokenRequest {
                token: token_val,
                keep: keep_vec,
                ttl_secs: ttl,
            };
            let url = format!("{}/v1/tokens/attenuate", base_url());
            let res = http().post(&url).json(&req).send()?;
            let child: serde_json::Value = res.error_for_status()?.json()?;
            println!("{}", serde_json::to_string_pretty(&child)?);
        }
        TokenCmd::Verify { token, require } => {
            let token_val: serde_json::Value = serde_json::from_str(&token)
                .map_err(|e| anyhow::anyhow!("token is not valid JSON: {e}"))?;
            let req = VerifyTokenRequest {
                token: token_val,
                require,
            };
            let url = format!("{}/v1/tokens/verify", base_url());
            let res = http().post(&url).json(&req).send()?;
            let body: VerifyTokenResponse = res.error_for_status()?.json()?;
            if body.valid {
                println!("valid");
                if let Some(rights) = body.rights {
                    println!("rights: {}", rights.join(", "));
                }
            } else {
                anyhow::bail!("invalid: {}", body.error.unwrap_or_default());
            }
        }
        TokenCmd::Show { token } => {
            let token_val: serde_json::Value = serde_json::from_str(&token)
                .map_err(|e| anyhow::anyhow!("token is not valid JSON: {e}"))?;
            println!("{}", serde_json::to_string_pretty(&token_val)?);
        }
    }
    Ok(())
}

fn cmd_hands(cmd: HandsCmd) -> anyhow::Result<()> {
    match cmd {
        HandsCmd::Run {
            module,
            plot,
            fuel,
            args,
        } => {
            let home = HelixHome::resolve()?;
            let plot_dir = home.plot_dir(&plot)?;
            let wasm = std::fs::read(&module)
                .map_err(|e| anyhow::anyhow!("failed to read module {}: {e}", module.display()))?;
            let atlas = helix_atlas::Atlas::open(home.clone());
            let trust = atlas.classify(
                &wasm,
                module.to_str(),
            )?;
            let mut cfg = helix_hands::HandsConfig::for_plot(&plot_dir).with_inherit_stdio(true);
            match &trust {
                helix_atlas::Trust::Trusted { name, .. } => {
                    eprintln!("atlas: trusted pin '{name}'");
                }
                helix_atlas::Trust::Untrusted {
                    reason,
                    fuel_cap,
                    ..
                } => {
                    eprintln!("atlas: untrusted ({reason}); fuel cap {fuel_cap}");
                    if fuel.is_none() {
                        cfg = cfg.with_fuel(*fuel_cap);
                    }
                }
            }
            if let Some(f) = fuel {
                cfg = cfg.with_fuel(f);
            }
            let guest_args = if args.is_empty() {
                vec![module
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("hands")
                    .to_string()]
            } else {
                args
            };
            cfg = cfg.with_args(guest_args);
            let result = helix_hands::run_module(&wasm, &cfg)?;
            println!("exit {}", result.exit_code);
            if result.exit_code != 0 {
                anyhow::bail!("module exited with {}", result.exit_code);
            }
        }
    }
    Ok(())
}

fn cmd_atlas(cmd: AtlasCmd) -> anyhow::Result<()> {
    let home = HelixHome::resolve()?;
    let atlas = helix_atlas::Atlas::open(home);
    match cmd {
        AtlasCmd::List => {
            for pin in atlas.list()? {
                let short = if pin.sha256.len() >= 12 {
                    &pin.sha256[..12]
                } else {
                    &pin.sha256
                };
                println!(
                    "{}  trusted={}  sha256={}  path={}",
                    pin.name, pin.trusted, short, pin.path
                );
            }
        }
        AtlasCmd::Pin { name, path } => {
            let pin = atlas.pin(&name, &path)?;
            println!("pinned {}  sha256={}", pin.name, pin.sha256);
        }
        AtlasCmd::Unpin { name } => {
            atlas.unpin(&name)?;
            println!("unpinned {name}");
        }
        AtlasCmd::Verify { name } => {
            let pin = atlas.verify_name(&name)?;
            println!("verified {}  sha256={}", pin.name, pin.sha256);
        }
    }
    Ok(())
}

fn cmd_plot(cmd: PlotCmd) -> anyhow::Result<()> {
    let home = HelixHome::resolve()?;
    match cmd {
        PlotCmd::Commit { message, plot } => {
            let meta = home.plot_commit(&plot, message.as_deref())?;
            println!(
                "committed {}  files={}  plot={plot}",
                meta.id, meta.file_count
            );
            if let Some(m) = &meta.message {
                println!("message: {m}");
            }
        }
        PlotCmd::List { plot } => {
            for c in home.plot_list(&plot)? {
                let short = if c.id.len() >= 12 { &c.id[..12] } else { &c.id };
                let msg = c.message.as_deref().unwrap_or("");
                println!(
                    "{}  {}  files={}  {}",
                    short, c.created_at, c.file_count, msg
                );
            }
        }
        PlotCmd::Rewind { prefix, plot } => {
            let meta = home.plot_rewind(&plot, &prefix)?;
            println!("rewound to {}  plot={plot}", meta.id);
        }
        PlotCmd::Status { plot } => {
            let (head, working) = home.plot_status(&plot)?;
            match head {
                Some(h) if h == working => {
                    println!("plot={plot}  HEAD={h}  clean");
                }
                Some(h) => {
                    println!("plot={plot}  HEAD={h}  dirty  working={working}");
                }
                None => {
                    println!("plot={plot}  HEAD=(none)  working={working}");
                }
            }
        }
    }
    Ok(())
}

fn cmd_files(cmd: FilesCmd) -> anyhow::Result<()> {
    let home = HelixHome::resolve()?;
    match cmd {
        FilesCmd::Ls { path, plot } => {
            for e in home.plot_list_files(&plot, &path)? {
                let kind = if e.is_dir { "dir" } else { "file" };
                println!("{kind}\t{}", e.path);
            }
        }
        FilesCmd::Read { path, plot } => {
            let body = home.plot_read_file(&plot, &path)?;
            print!("{body}");
            if !body.ends_with('\n') {
                println!();
            }
        }
        FilesCmd::Write {
            path,
            content,
            plot,
        } => {
            let body = if let Some(c) = content {
                c
            } else {
                let mut buf = String::new();
                io::stdin().read_to_string(&mut buf)?;
                buf
            };
            home.plot_write_file(&plot, &path, &body)?;
            println!("wrote {path}");
        }
        FilesCmd::Delete { path, plot } => {
            home.plot_delete_file(&plot, &path)?;
            println!("deleted {path}");
        }
    }
    Ok(())
}

fn cmd_mail(cmd: MailCmd) -> anyhow::Result<()> {
    let home = HelixHome::resolve()?;
    let pack = home.read_pack().unwrap_or_else(|_| "hearthside".into());
    Mailbox::require_desk_plus(&pack)?;
    let mailbox = Mailbox::open(home)?;
    match cmd {
        MailCmd::Status => println!("{}", mailbox.status()?),
        MailCmd::List { folder, safe } => {
            for m in mailbox.list(&folder)? {
                if safe {
                    let s = Mailbox::safe_view(&m);
                    println!("{}  {}  {}  {}", s.id, s.folder, s.from, s.subject);
                } else {
                    println!("{}  {}  {}  {}", m.id, m.folder, m.from, m.subject);
                }
            }
        }
        MailCmd::Read { id, safe } => {
            let m = mailbox.read(&id)?;
            if safe {
                let s = Mailbox::safe_view(&m);
                println!(
                    "id={}\nfolder={}\nfrom={}\nto={}\nsubject={}\n\n{}",
                    s.id, s.folder, s.from, s.to, s.subject, s.body
                );
            } else {
                println!(
                    "id={}\nfolder={}\nfrom={}\nto={}\nsubject={}\n\n{}",
                    m.id, m.folder, m.from, m.to, m.subject, m.body
                );
            }
        }
        MailCmd::Draft {
            to,
            subject,
            body,
            oauth_ref,
        } => {
            let body = if let Some(b) = body {
                b
            } else {
                let mut buf = String::new();
                io::stdin().read_to_string(&mut buf)?;
                buf
            };
            let m = mailbox.draft(&to, &subject, &body, oauth_ref.as_deref())?;
            println!("{}  draft  to={}  subject={}", m.id, m.to, m.subject);
        }
        MailCmd::Seed {
            from,
            subject,
            body,
        } => {
            let body = body.unwrap_or_else(|| {
                "Your login code is 482913. Open https://auth.example.com/magic?token=abc to continue.".into()
            });
            let m = mailbox.seed_inbox(&from, &subject, &body)?;
            println!("{}  inbox  from={}  subject={}", m.id, m.from, m.subject);
        }
        MailCmd::Send { id, grant } => {
            let m = mailbox.send_with_grant(&id, &grant)?;
            println!(
                "{}  outbox  to={}  subject={}  grant={}",
                m.id, m.to, m.subject, grant
            );
        }
    }
    Ok(())
}

fn decide_grant(id: &str, decision: GrantDecision) -> anyhow::Result<()> {
    let url = format!("{}/v1/grants/{id}/decide", base_url());
    let res = http()
        .post(&url)
        .json(&DecideGrantRequest { decision })
        .send()?;
    let g: helix_protocol::Grant = res.error_for_status()?.json()?;
    println!("{}  {:?}  {:?}", g.id, g.status, g.scope);
    Ok(())
}
