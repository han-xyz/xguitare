use xguitare_core::Preset;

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
