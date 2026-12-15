//! Decides what the closed island shows when several things happen at once (PRD 5.10).

/// Most urgent first. The order of this list is the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Activity { TimerDone, AgentWaiting, Drop, Notice, Timer, Music, AgentWorking, Rest }

/// The pill takes the most urgent, the round satellite takes the next one that has a small form.
pub fn choose(active: &[Activity]) -> (Activity, Option<Activity>) {
    let mut a: Vec<_> = active.iter().copied().filter(|x| *x != Activity::Rest).collect();
    a.sort(); a.dedup();
    let Some(&first) = a.first() else { return (Activity::Rest, None) };
    // A drop or a finished timer deserves the whole stage.
    if matches!(first, Activity::Drop | Activity::TimerDone) { return (first, None); }
    (first, a[1..].iter().copied().find(|x| matches!(x, Activity::Timer | Activity::Music | Activity::AgentWorking)))
}

#[cfg(test)]
mod tests {
    use super::{choose, Activity::*};
    #[test]
    fn order() {
        assert_eq!(choose(&[]), (Rest, None));
        assert_eq!(choose(&[Music, Timer]), (Timer, Some(Music)));
        assert_eq!(choose(&[AgentWorking, Music, AgentWaiting]), (AgentWaiting, Some(Music)));
        assert_eq!(choose(&[Drop, Music]), (Drop, None));
        assert_eq!(choose(&[Music, AgentWorking]), (Music, Some(AgentWorking)));
    }
}
