//! Sessionize client, data structures, and conversions to domain data
//! structures

use crate::{constants::*, domain::*};

use bytes::Bytes;
use itertools::Itertools;
use jiff::civil::{Date, DateTime, Time};
use serde::Deserialize;
use tokio::join;

/// Serde deserialize bools from strings containing `"true"` or `"false"`
fn deserialize_bool_from_str<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::de::Deserializer<'de>,
{
    let s: &str = serde::de::Deserialize::deserialize(deserializer)?;

    match s {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(serde::de::Error::unknown_variant(s, &["true", "false"])),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeRoom {
    name: String,
    session: SessionizeSession,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeSpeaker {
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeSession {
    id: String,
    title: String,
    is_service_session: bool,
    is_plenum_session: bool,
    starts_at: DateTime,
    ends_at: DateTime,
    description: Option<String>,
    categories: Vec<SessionizeCategory>,
    speakers: Vec<SessionizeSpeaker>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeCategoryItem {
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeCategory {
    name: String,
    category_items: Vec<SessionizeCategoryItem>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeSlot {
    slot_start: Time,
    rooms: Vec<SessionizeRoom>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeDay {
    date: Date,
    time_slots: Vec<SessionizeSlot>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeAllMetadata {
    sessions: Vec<SessionizeSessionMetadata>,
    speakers: Vec<SessionizeSpeakerMetadata>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeSessionMetadata {
    id: String,
    question_answers: Vec<SessionizeQuestionAnswers>,
    recording_url: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeSpeakerMetadata {
    id: String,
    full_name: String,
    bio: Option<String>,
    tag_line: Option<String>,
    profile_picture: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionizeQuestionAnswers {
    question_id: usize,
    #[serde(deserialize_with = "deserialize_bool_from_str")]
    answer_value: bool,
}

impl TryFrom<(SessionizeSession, &SessionizeSessionMetadata)> for Session {
    type Error = String;

    fn try_from(
        (value, metadata): (SessionizeSession, &SessionizeSessionMetadata),
    ) -> Result<Self, Self::Error> {
        let category = SessionCategory::try_from(&value)?;

        Ok(Session {
            title: value.title,
            is_service_session: value.is_service_session,
            is_plenum_session: value.is_plenum_session,
            is_english: metadata
                .question_answers
                .iter()
                .find(|x| x.question_id == 114013)
                .is_some_and(|x| x.answer_value),
            is_continuation: false,
            starts_at: value.starts_at.in_tz("Europe/Oslo").unwrap().into(),
            ends_at: value.ends_at.in_tz("Europe/Oslo").unwrap().into(),
            description: value.description,
            recording_url: metadata.recording_url.clone(),
            category,
            speakers: value
                .speakers
                .into_iter()
                .map(|x| x.name)
                .collect::<Vec<_>>(),
        })
    }
}

impl TryFrom<&SessionizeSession> for SessionCategory {
    type Error = String;

    fn try_from(session: &SessionizeSession) -> Result<Self, Self::Error> {
        match session.title.as_str() {
            "Registration" => Ok(SessionCategory::Registration),
            "Open spaces" => Ok(SessionCategory::OpenSpaces),
            "Welcome from the organizers" => Ok(SessionCategory::ConferenceIntro),
            "Lunch" => Ok(SessionCategory::Lunch),
            "Break" => Ok(SessionCategory::Break),
            "Conference dinner" => Ok(SessionCategory::Dinner),
            "Speaker's dinner" => Ok(SessionCategory::Dinner),
            "To be announced" => Ok(SessionCategory::ToBeAnnounced),
            "Day ends" => Ok(SessionCategory::DayEnds),
            title if { session.is_service_session && title.contains("Lunch") } => Ok(SessionCategory::Lunch),
            _ => {
                let accepted_as = session
                    .categories
                    .iter()
                    .filter(|x| x.name == "Session accepted as format")
                    .collect::<Vec<_>>();

                if accepted_as.len() != 1 {
                    return Err(format!(
                        "All session categories that are not based on title name must have one single \"Session accepted as format\" category, {}, does not",
                        session.title
                    ));
                }

                let category_items = &accepted_as[0].category_items;

                if category_items.len() != 1 {
                    return Err(format!(
                        "All \"Session accepted as format\" categories must have one single category item, {}, does not",
                        session.title
                    ));
                }

                match category_items[0].name.as_str() {
                    "Keynote" => Ok(SessionCategory::Keynote),
                    "Experience Report" => Ok(SessionCategory::ExperienceReport),
                    "Lightning Talk" => Ok(SessionCategory::LightningTalk),
                    "Workshop 1,5h" => Ok(SessionCategory::Workshop90),
                    "Workshop 3h" => Ok(SessionCategory::Workshop180),
                    "Special Workshop" => Ok(SessionCategory::SpecialWorkshop),
                    "Plenum" => Ok(SessionCategory::Plenum),
                    x => Err(format!(
                        "Couldn't figure out category on {}. The 'accepted as' category was: {}",
                        session.title, x
                    )),
                }
            }
        }
    }
}

impl TryFrom<(&SessionizeAllMetadata, &SessionizeDayToDayIntermediate)> for Session {
    type Error = String;

    fn try_from(
        (metadata, intermediate): (&SessionizeAllMetadata, &SessionizeDayToDayIntermediate),
    ) -> Result<Self, Self::Error> {
        let session_metadata = metadata
            .sessions
            .iter()
            .find(|y| y.id == intermediate.room.session.id)
            .unwrap_or_else(|| {
                panic!(
                    "Couldn't find session metadata for session ID: {}",
                    intermediate.room.session.id
                )
            });
        Ok(Session {
            title: intermediate.room.session.title.clone(),
            is_service_session: intermediate.room.session.is_service_session,
            is_plenum_session: intermediate.room.session.is_plenum_session,
            is_english: session_metadata
                .question_answers
                .iter()
                .find(|x| x.question_id == 114013)
                .is_some_and(|x| x.answer_value),
            is_continuation: intermediate.continuation,
            starts_at: intermediate
                .room
                .session
                .starts_at
                .in_tz("Europe/Oslo")
                .unwrap()
                .into(),
            ends_at: intermediate
                .room
                .session
                .ends_at
                .in_tz("Europe/Oslo")
                .unwrap()
                .into(),
            recording_url: session_metadata.recording_url.clone(),
            description: intermediate.room.session.description.clone(),
            category: SessionCategory::try_from(&intermediate.room.session)?,
            speakers: intermediate
                .room
                .session
                .speakers
                .iter()
                .cloned()
                .map(|x| x.name)
                .collect::<Vec<_>>(),
        })
    }
}

/// Intermediate struct used while converting a SessionizeDay to a proper Day
struct SessionizeDayToDayIntermediate {
    continuation: bool,
    room: SessionizeRoom,
}

impl
    TryFrom<(
        &SessionizeAllMetadata,
        Vec<SessionizeDayToDayIntermediate>,
        Option<DateTime>,
    )> for Slot
{
    type Error = String;

    fn try_from(
        (metadata, intermediates, ends_at): (
            &SessionizeAllMetadata,
            Vec<SessionizeDayToDayIntermediate>,
            Option<DateTime>,
        ),
    ) -> Result<Self, Self::Error> {
        let new_rooms = intermediates
            .into_iter()
            .into_group_map_by(|x| x.room.name.clone())
            .into_iter()
            .map(|x| Room {
                name: x.0,
                sessions: x
                    .1
                    .into_iter()
                    .map(|x| Session::try_from((metadata, &x)).unwrap())
                    .collect::<Vec<_>>(),
            })
            .sorted()
            .collect::<Vec<_>>();
        Ok(Slot {
            starts_at: new_rooms
                .iter()
                .flat_map(|x| &x.sessions)
                .find_or_first(|session| !session.is_continuation)
                .unwrap()
                .starts_at
                .clone(),
            ends_at: ends_at
                .unwrap_or_else(|| {
                    new_rooms
                        .iter()
                        .flat_map(|x| &x.sessions)
                        .map(|x| x.ends_at.clone())
                        .max()
                        .unwrap()
                        .in_tz("Europe/Oslo")
                        .unwrap()
                        .into()
                })
                .in_tz("Europe/Oslo")
                .unwrap()
                .into(),
            rooms: new_rooms,
        })
    }
}

/// An awkwardly complex transform from `SessionizeDay` to `Day`. We need two
/// sets of data for this for the current approach. An alternative would be not
/// relying on Sessionize slots, but this works without _too much_ awkwardness.
///
/// Single slot single room non-content sessions are used to chunk up the
/// Sessionize slots to match the ones we use. Continuation sessions are also
/// created here.
impl TryFrom<(SessionizeDay, &SessionizeAllMetadata)> for Day {
    type Error = String;

    fn try_from(
        (day, metadata): (SessionizeDay, &SessionizeAllMetadata),
    ) -> Result<Self, Self::Error> {
        let mut current_intermediates: Vec<SessionizeDayToDayIntermediate> = Vec::new();
        let mut slots: Vec<Slot> = Vec::new();

        for slot in day.time_slots.into_iter().peekable() {
            if let [non_content_room] = slot.rooms.as_slice()
                && let category = SessionCategory::try_from(&non_content_room.session)?
                && !is_session_category_content(&category)
            {
                if !current_intermediates.is_empty() {
                    let x = std::mem::take(&mut current_intermediates);
                    let mut continuations = x
                        .iter()
                        .filter(|x| x.room.session.ends_at > non_content_room.session.starts_at)
                        .map(|x| SessionizeDayToDayIntermediate {
                            room: x.room.clone(),
                            continuation: true,
                        })
                        .collect::<Vec<_>>();

                    current_intermediates.append(&mut continuations);

                    println!("{:?}", non_content_room.session.starts_at);
                    slots.push(Slot::try_from((
                        metadata,
                        x,
                        Some(non_content_room.session.starts_at),
                    ))?);
                };

                slots.push(Slot {
                    //starts_at: day.date.and_utc().with_time(slot.slot_start).unwrap(),
                    starts_at: slot
                        .slot_start
                        .to_datetime(day.date)
                        .in_tz("Europe/Oslo")
                        .unwrap()
                        .into(),
                    ends_at: non_content_room
                        .session
                        .ends_at
                        .in_tz("Europe/Oslo")
                        .unwrap()
                        .into(),
                    rooms: vec![Room {
                        name: non_content_room.name.clone(),
                        sessions: vec![Session::try_from((
                            metadata,
                            &SessionizeDayToDayIntermediate {
                                room: non_content_room.clone(),
                                continuation: false,
                            },
                        ))?],
                    }],
                });
            } else {
                current_intermediates.append(
                    &mut slot
                        .rooms
                        .into_iter()
                        .map(|x| SessionizeDayToDayIntermediate {
                            continuation: false,
                            room: x,
                        })
                        .collect::<Vec<_>>(),
                );
            }
        }

        if !current_intermediates.is_empty() {
            slots.push(Slot::try_from((
                metadata,
                std::mem::take(&mut current_intermediates),
                None,
            ))?);
        }

        Ok(Day {
            date: day.date,
            time_slots: slots,
        })
    }
}

impl TryFrom<SessionizeSpeakerMetadata> for Speaker {
    type Error = String;

    fn try_from(speaker: SessionizeSpeakerMetadata) -> Result<Self, Self::Error> {
        Ok(Speaker {
            name: speaker.full_name,
            title: speaker.tag_line,
            bio: speaker.bio,
            profile_picture: speaker.profile_picture.map(|x| ProfilePicture { id: x }),
        })
    }
}

/// Parse data from Sessionize into domain data structures
pub fn program_parse(
    grid_smart: &str,
    all_metadata: &str,
) -> Result<Vec<Day>, Box<dyn std::error::Error>> {
    let days: Vec<SessionizeDay> = serde_json::from_str(grid_smart)?;
    let all: SessionizeAllMetadata = serde_json::from_str(all_metadata)?;
    let days = days
        .into_iter()
        .map(|x| Day::try_from((x, &all)))
        .collect::<Result<Vec<Day>, String>>()?;

    Ok(days)
}

/// Parse speaker data from Sessionize into domain data structure
pub fn speakers_parse(all_metadata: String) -> Result<Vec<Speaker>, Box<dyn std::error::Error>> {
    let all: SessionizeAllMetadata = serde_json::from_str(&all_metadata)?;
    let speakers = all
        .speakers
        .into_iter()
        .map(Speaker::try_from)
        .collect::<Result<Vec<Speaker>, String>>()?;

    Ok(speakers)
}

/// Fetch `GridSmart` and `All` JSONs from Sessionize API in parallel.
pub async fn fetch_sessionize_data() -> reqwest::Result<(String, String)> {
    let (grid_smart, all_metadata) = join!(
        async { reqwest::get(GRID_SMART_URL).await?.text().await },
        async { reqwest::get(ALL_METADATA_URL).await?.text().await },
    );

    Ok((grid_smart?, all_metadata?))
}

pub async fn fetch_profile_picture(
    profile_picture: &ProfilePicture,
) -> Result<Bytes, Box<dyn std::error::Error>> {
    let url = &profile_picture.id;
    Ok(reqwest::get(url).await?.bytes().await?)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use jiff::civil::Date;

    use super::*;

    #[test]
    fn test_program_parse() {
        let days = fs::read_to_string("test_fixtures/GridSmart.json").unwrap();
        let all = fs::read_to_string("test_fixtures/All.json").unwrap();

        let mut days = program_parse(&days, &all).unwrap();
        days[0].time_slots.truncate(1);
        days[0].time_slots[0].rooms.truncate(1);
        days[0].time_slots[0].rooms[0].sessions.truncate(1);

        assert_eq!(
            days[0],
            Day {
                date: Date::new(2027, 3, 17).unwrap(),
                time_slots: vec![Slot {
                    starts_at: "2027-03-17T07:00:00Z".parse().unwrap(),
                    ends_at: "2027-03-17T08:00:00Z".parse().unwrap(),
                    rooms: vec![Room {
                        name: "Reception area".to_string(),
                        sessions: vec![Session {
                            title: "Registration".to_string(),
                            is_english: false,
                            is_continuation: false,
                            is_service_session: true,
                            is_plenum_session: false,
                            starts_at: "2027-03-17T07:00:00Z".parse().unwrap(),
                            ends_at: "2027-03-17T08:00:00Z".parse().unwrap(),
                            recording_url: None,
                            description: None,
                            category: SessionCategory::Registration,
                            speakers: vec![],
                        }]
                    }]
                }],
            }
        )
    }

    #[test]
    fn test_continuation_end_with_parallel_sessions_parse() {
        let days = fs::read_to_string("test_fixtures/GridSmart.json").unwrap();
        let all = fs::read_to_string("test_fixtures/All.json").unwrap();

        let days = program_parse(&days, &all).unwrap();

        assert_eq!(
            // Test a long continuation at the same time as single-slot sessions
            days[0].time_slots[0].starts_at,
            "2027-03-17T07:00:00Z".parse().unwrap(),
        )
    }

    #[test]
    fn test_speakers_parse() {
        let all = fs::read_to_string("test_fixtures/All.json").unwrap();

        let speakers = speakers_parse(all).unwrap();

        assert_eq!(
            speakers[0],
            Speaker {
                name: "Test Tester".into(),
                title: Some("Some tester".into()),
                bio: Some("Test bio".into()),
                profile_picture: Some(ProfilePicture {
                    id: "https://cdn.sessionize.com/image/3fb0ef72-6ac0-42a6-a4ad-39dfa97d75f7.jpg"
                        .into()
                }),
            }
        )
    }
}
