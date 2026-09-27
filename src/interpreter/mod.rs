use crate::domain::{Cfg, DetailLevel};

/** Interpretes the cfg and outputs a rule prompt */
fn interprete_cfg_ctx(cfg: &Cfg) -> String {
    let mut lines: Vec<String> = Vec::new();

    // 1. COMMIT SECTION
    let commit_data = &cfg.commit;

    // 1.a: scope_required
    lines.push(if commit_data.scope_required {
        "scope required: scope is required, derive from the changed file paths".into()
    } else {
        "".into()
    });

    // 1.b: max_subject_length
    lines.push(match &commit_data.max_subject_length {
        Some(n) => format!("max subject length: subject line max {n} characters"),
        None => "".into(),
    });

    // 1.c: max_body_length
    lines.push(match &commit_data.max_body_length {
        Some(n) => format!("max body length: body max {n} characters"),
        None => "".into(),
    });

    // 1.d: include_file_names
    lines.push(if commit_data.include_file_names {
        "include file names: include the file names from the diff itself".into()
    } else {
        "".into()
    });

    // TODO: 1.e: include_author -- skipped

    // 1.f: detail_level
    lines.push(match commit_data.detail_level {
        DetailLevel::Minimal => {
            "body: 1-2 bullet points max, only if changes are non-trivial".into()
        }
        DetailLevel::Standard => {
            "body: 2-4 bullet points max, only if changes are non-trivial".into()
        }
        DetailLevel::Detailed => {
            "body: detailed explanation of what changed and why, use as many bullets as needed"
                .into()
        }
    });

    // 1.g: type_prefix
    lines.push(if commit_data.style.type_prefix {
        format!(
            "type prefix: {}",
            commit_data.style.allowed_types.join(", ")
        )
    } else {
        "".into()
    });

    // 1.h: capitalize_subject
    lines.push(if commit_data.style.capitalize_subject {
        "capitalize subject: capitalize first letter of subject line".into()
    } else {
        "capitalize subject: lowercase first letter of subject line".into()
    });

    // 1.i: use_imperative_mood
    lines.push(if commit_data.style.use_imperative_mood {
        "use imperative mood, e.g. 'add' not 'added' or 'adds'".into()
    } else {
        "".into()
    });

    lines
        .iter()
        .filter(|l| !l.is_empty())
        .map(|l| l.into())
        .collect::<Vec<String>>()
        .join("\n")
}

/** Interpretes the diff and rules and outputs a prompt for the Oracle Layer
to ingest */
pub fn interprete_ctx(diff_on_staged_files: String, cfg: &Cfg) -> String {
    let prompt = format!(
        r#"
Generate a git commit message.

Rules:
{}

Diff:
{diff_on_staged_files}

Output only the commit message, no explanation."#,
        // FIXME: There is a loophole here, everytime the app tries to generate prompt,
        // it will try to interprete the cfg even though the cfg hasn't changed a bit
        interprete_cfg_ctx(cfg)
    );

    prompt
}
