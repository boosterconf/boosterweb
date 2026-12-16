//! The Booster domain data structures and functions.

use std::cmp::Ordering;

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, TimeZone};
use chrono_tz::Europe::Oslo;

/// Interpret a naive (wall clock) date time as Norwegian local time. The
/// conference takes place in Norway, and Sessionize gives us naive local times.
pub fn oslo_time(naive: NaiveDateTime) -> DateTime<FixedOffset> {
    Oslo.from_local_datetime(&naive)
        .single()
        .unwrap_or_else(|| panic!("Ambiguous or non-existent local time in Europe/Oslo: {naive}"))
        .fixed_offset()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    pub date: NaiveDate,
    pub time_slots: Vec<Slot>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Slot {
    pub starts_at: DateTime<FixedOffset>,
    pub ends_at: DateTime<FixedOffset>,
    pub rooms: Vec<Room>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Room {
    pub name: String,
    pub sessions: Vec<Session>,
}

impl PartialOrd for Room {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Rooms containing experience reports always come first, thereafter we go
/// alphabetical by room name
impl Ord for Room {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let ordering = match (
            self.sessions
                .iter()
                .any(|x| x.category == SessionCategory::ExperienceReport),
            other
                .sessions
                .iter()
                .any(|x| x.category == SessionCategory::ExperienceReport),
        ) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => Ordering::Equal,
        };

        ordering.then(self.name.cmp(&other.name))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Session {
    pub title: String,
    pub is_service_session: bool,
    pub is_plenum_session: bool,
    /// Is this the continuation of a session that span one or more breaks?
    /// Should be in a view layer.
    pub is_continuation: bool,
    pub is_english: bool,
    pub starts_at: DateTime<FixedOffset>,
    pub ends_at: DateTime<FixedOffset>,
    pub description: Option<String>,
    pub category: SessionCategory,
    pub recording_url: Option<String>,
    /// Speakers are assumed to have unique names across the whole site.
    /// Sessionize has IDs for when we need to handle duplicates
    /// In the future, maybe this should be a pointer to the actual Speaker domain structure instance?
    pub speakers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionCategory {
    ExperienceReport,
    LightningTalk,
    Workshop90,
    Workshop180,
    Break,
    Keynote,
    Registration,
    DayEnds,
    Lunch,
    Dinner,
    ToBeAnnounced,
    ConferenceIntro,
    OpenSpaces,
    SpecialWorkshop,
    Plenum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speaker {
    pub name: String,
    pub title: Option<String>,
    pub bio: Option<String>,
    pub profile_picture: Option<ProfilePicture>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfilePicture {
    pub id: String,
}

pub fn is_session_category_content(session_category: &SessionCategory) -> bool {
    match session_category {
        SessionCategory::Break => false,
        SessionCategory::Lunch => false,
        SessionCategory::Registration => false,
        SessionCategory::ConferenceIntro => false,
        SessionCategory::DayEnds => false,
        SessionCategory::ToBeAnnounced => true,
        SessionCategory::Dinner => false,
        SessionCategory::Keynote => true,
        SessionCategory::OpenSpaces => true,
        SessionCategory::LightningTalk => true,
        SessionCategory::ExperienceReport => true,
        SessionCategory::Workshop90 => true,
        SessionCategory::Workshop180 => true,
        SessionCategory::SpecialWorkshop => true,
        SessionCategory::Plenum => true,
    }
}

pub fn session_has_end(session_category: &SessionCategory) -> bool {
    match session_category {
        SessionCategory::Break => true,
        SessionCategory::Lunch => true,
        SessionCategory::Registration => true,
        SessionCategory::ConferenceIntro => true,
        SessionCategory::DayEnds => false,
        SessionCategory::ToBeAnnounced => true,
        SessionCategory::Dinner => false,
        SessionCategory::Keynote => true,
        SessionCategory::OpenSpaces => true,
        SessionCategory::LightningTalk => true,
        SessionCategory::ExperienceReport => true,
        SessionCategory::Workshop90 => true,
        SessionCategory::Workshop180 => true,
        SessionCategory::SpecialWorkshop => true,
        SessionCategory::Plenum => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_ordering() {
        let mut rooms = [
            Room {
                name: "C".into(),
                sessions: vec![Session {
                    title: "Workshop".into(),
                    is_service_session: false,
                    is_plenum_session: false,
                    is_continuation: false,
                    is_english: false,
                    starts_at: DateTime::default(),
                    ends_at: DateTime::default(),
                    recording_url: None,
                    description: None,
                    category: SessionCategory::Workshop90,
                    speakers: Vec::new(),
                }],
            },
            Room {
                name: "X".into(),
                sessions: vec![Session {
                    title: "Experience report".into(),
                    is_service_session: false,
                    is_plenum_session: false,
                    is_continuation: false,
                    is_english: false,
                    starts_at: DateTime::default(),
                    ends_at: DateTime::default(),
                    recording_url: None,
                    description: None,
                    category: SessionCategory::ExperienceReport,
                    speakers: Vec::new(),
                }],
            },
            Room {
                name: "B".into(),
                sessions: vec![Session {
                    title: "Workshop".into(),
                    is_service_session: false,
                    is_plenum_session: false,
                    is_continuation: false,
                    is_english: false,
                    starts_at: DateTime::default(),
                    ends_at: DateTime::default(),
                    recording_url: None,
                    description: None,
                    category: SessionCategory::Workshop90,
                    speakers: Vec::new(),
                }],
            },
            Room {
                name: "Y".into(),
                sessions: vec![Session {
                    title: "Experience report".into(),
                    is_service_session: false,
                    is_plenum_session: false,
                    is_continuation: false,
                    is_english: false,
                    starts_at: DateTime::default(),
                    ends_at: DateTime::default(),
                    recording_url: None,
                    description: None,
                    category: SessionCategory::ExperienceReport,
                    speakers: Vec::new(),
                }],
            },
        ];

        rooms.sort();

        assert_eq!(
            vec!["X", "Y", "B", "C"],
            rooms.into_iter().map(|x| x.name).collect::<Vec<_>>()
        );
    }
}
