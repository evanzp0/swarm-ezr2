#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadPriority {
    Ignored,
    Normal,
    High,
    Maximum,
    Mixed,
}

impl DownloadPriority {
    pub fn to_lt(self) -> u8 {
        match self {
            DownloadPriority::Ignored => 0,
            DownloadPriority::Normal => 4,
            DownloadPriority::High => 6,
            DownloadPriority::Maximum => 7,
            DownloadPriority::Mixed => 0,
        }
    }

    pub fn from_lt(v: u8) -> DownloadPriority {
        match v {
            0 => DownloadPriority::Ignored,
            1..=5 => DownloadPriority::Normal,
            6 => DownloadPriority::High,
            7..=u8::MAX => DownloadPriority::Maximum,
        }
    }

    pub fn from_bool(enabled: bool) -> DownloadPriority {
        if enabled {
            DownloadPriority::Normal
        } else {
            DownloadPriority::Ignored
        }
    }

    pub fn is_ignored(self) -> bool {
        matches!(self, DownloadPriority::Ignored | DownloadPriority::Mixed)
    }
}

#[derive(Clone, Debug)]
pub struct FilePlan {
    pub priorities: Vec<DownloadPriority>,
}

impl FilePlan {
    pub fn all_normal(count: usize) -> FilePlan {
        FilePlan {
            priorities: vec![DownloadPriority::Normal; count],
        }
    }

    pub fn to_lt(&self) -> Vec<bool> {
        self.priorities.iter().map(|p| !p.is_ignored()).collect()
    }

    pub fn mixed(&self) -> DownloadPriority {
        let mut any_ignored = false;
        let mut any_selected = false;
        for p in &self.priorities {
            if p.is_ignored() {
                any_ignored = true;
            } else {
                any_selected = true;
            }
        }
        if any_ignored && any_selected {
            DownloadPriority::Mixed
        } else if any_ignored {
            DownloadPriority::Ignored
        } else {
            DownloadPriority::Normal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qbt_priority_mapping_is_source_faithful() {
        assert_eq!(DownloadPriority::Ignored.to_lt(), 0);
        assert_eq!(DownloadPriority::Normal.to_lt(), 4);
        assert_eq!(DownloadPriority::High.to_lt(), 6);
        assert_eq!(DownloadPriority::Maximum.to_lt(), 7);
        assert_eq!(DownloadPriority::from_lt(0), DownloadPriority::Ignored);
        assert_eq!(DownloadPriority::from_lt(4), DownloadPriority::Normal);
        assert_eq!(DownloadPriority::from_lt(6), DownloadPriority::High);
        assert_eq!(DownloadPriority::from_lt(7), DownloadPriority::Maximum);
        assert_eq!(
            DownloadPriority::from_bool(false).to_lt(),
            0,
            "qBt Ignore→lt 不下载"
        );
    }

    #[test]
    fn file_plan_mixed_detection() {
        let plan = FilePlan {
            priorities: vec![
                DownloadPriority::Normal,
                DownloadPriority::Ignored,
                DownloadPriority::High,
            ],
        };
        assert_eq!(plan.mixed(), DownloadPriority::Mixed);
        assert_eq!(plan.to_lt(), vec![true, false, true]);
        let all = FilePlan::all_normal(3);
        assert_eq!(all.mixed(), DownloadPriority::Normal);
        let none = FilePlan {
            priorities: vec![DownloadPriority::Ignored; 2],
        };
        assert_eq!(none.mixed(), DownloadPriority::Ignored);
    }
}
