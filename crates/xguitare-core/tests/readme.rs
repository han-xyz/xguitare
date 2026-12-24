use xguitare_core::Preset;
use xguitare_dsp::amp_model::MODELS;

const README: &str = include_str!("../../../README.md");
const CRUNCH: &str = include_str!("../bank/02-crunch.toml");
const LEAD: &str = include_str!("../bank/03-lead.toml");

fn readme_crunch_sample() -> &'static str {
    let intro = README
        .find("The starter Preset `02-crunch.toml`:")
        .expect("README names the 02-crunch.toml sample");
    let after_intro = &README[intro..];
    let open = after_intro.find("```toml\n").expect("a toml block follows") + "```toml\n".len();
    let block = &after_intro[open..];
    let close = block.find("```").expect("the toml block is closed");
    &block[..close]
}

fn readme_get_amp_level() -> f32 {
    let command = "$ xguitare get amp\n";
    let open = README.find(command).expect("README shows `get amp`") + command.len();
    let block = &README[open..];
    let close = block.find("```").expect("the console block is closed");
    block[..close]
        .lines()
        .find_map(|line| line.strip_prefix("amp.level = ")?.strip_suffix(" dB"))
        .expect("the `get amp` output has an amp.level line")
        .parse()
        .expect("amp.level is a number")
}

#[test]
fn readme_crunch_sample_equals_bank_file() {
    assert_eq!(readme_crunch_sample(), CRUNCH);
}

#[test]
fn readme_get_amp_level_equals_the_lead_preset() {
    let lead = Preset::parse(LEAD).unwrap();
    let amp = lead
        .modules
        .iter()
        .find(|module| module.type_name == "amp")
        .expect("Lead holds an amp");
    let level = amp.params.iter().find(|(name, _)| name == "level");
    assert_eq!(level.map(|&(_, value)| value), Some(readme_get_amp_level()));
}

#[test]
fn readme_amp_trim_column_equals_the_model_tables() {
    for (number, model) in MODELS.iter().enumerate() {
        let row = format!("| `{}` ({number}) |", model.name);
        let trim = README
            .lines()
            .find(|line| line.starts_with(&row))
            .and_then(|line| line.split('|').nth(3))
            .expect("the Amp model table has a row for each model");
        let at_default = format!("{:.1} dB", model.trim_db_at(50.0, 50.0)).replace('-', "−");
        assert_eq!(trim.trim(), at_default, "{}", model.name);
    }
}
