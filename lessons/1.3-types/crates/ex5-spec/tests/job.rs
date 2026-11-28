use types_job::{Job, Step, advance};

#[test]
fn happy_path() {
    let j = advance(Job::Queued, Step::Start);
    assert_eq!(j, Job::Translating { attempt: 1 });
    let j = advance(j, Step::TranslateOk("hola".to_string()));
    assert_eq!(
        j,
        Job::Speaking {
            text: "hola".to_string()
        }
    );
    assert_eq!(
        advance(j, Step::SpeakOk(1200)),
        Job::Done { audio_ms: 1200 }
    );
}

#[test]
fn retries_then_fails() {
    let j = advance(Job::Translating { attempt: 1 }, Step::TranslateErr);
    assert_eq!(j, Job::Translating { attempt: 2 });
    let j = advance(Job::Translating { attempt: 3 }, Step::TranslateErr);
    assert_eq!(
        j,
        Job::Failed {
            reason: "translation failed 3 times".to_string()
        }
    );
}

#[test]
fn final_states_stay() {
    assert_eq!(
        advance(Job::Done { audio_ms: 5 }, Step::Start),
        Job::Done { audio_ms: 5 }
    );
    let failed = Job::Failed {
        reason: "x".to_string(),
    };
    assert_eq!(
        advance(failed, Step::SpeakOk(1)),
        Job::Failed {
            reason: "x".to_string()
        }
    );
}

#[test]
fn unexpected_step_fails() {
    let want = Job::Failed {
        reason: "unexpected step".to_string(),
    };
    assert_eq!(advance(Job::Queued, Step::SpeakOk(5)), want);
    assert_eq!(
        advance(
            Job::Speaking {
                text: String::new()
            },
            Step::Start
        ),
        want
    );
}
