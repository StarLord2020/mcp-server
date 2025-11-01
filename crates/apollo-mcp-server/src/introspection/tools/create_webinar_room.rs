//! Tool for creating recurring webinar rooms via GraphQL.
//!
//! This tool executes only the mutation `videoMeetingCreateWebinarRoom`
//! and is designed for automated or assistant-driven meeting creation.

use crate::errors::McpError;
use crate::graphql::{self, OperationDetails};
use crate::schema_from_type;
use reqwest::header::{HeaderMap, HeaderValue};
use rmcp::model::{ErrorCode, Tool};
use rmcp::schemars::JsonSchema;
use rmcp::serde_json::Value;
use rmcp::{schemars, serde_json};
use serde::Deserialize;

/// The name of the tool that creates webinar rooms
pub const CREATE_WEBINAR_ROOM_TOOL_NAME: &str = "create_webinar_room";

#[derive(Clone)]
pub struct CreateWebinarRoom {
    pub tool: Tool,
}

/// Input for the create_webinar_room tool.
/// Accepts the webinar creation input object and optional headers.
#[derive(JsonSchema, Deserialize)]
pub struct Input {
    /// The GraphQL input object for the mutation.
    /// Expected: `VideoMeetingCreateWebinarRoomInput` shape.
    input: Value,

    /// Optional headers to include (e.g., Authorization, tenant identifiers).
    #[serde(default)]
    headers: Option<serde_json::Map<String, Value>>,
}

impl CreateWebinarRoom {
    pub fn new() -> Self {
        let description = r#"
Create a new recurring webinar room using the GraphQL mutation `videoMeetingCreateWebinarRoom`.

This tool is dedicated to creating webinar-type video meetings.
Provide the `input` object matching `VideoMeetingCreateWebinarRoomInput`.

Example mutation (for reference):

mutation CreateWebinarRoom($input: VideoMeetingCreateWebinarRoomInput!) {
  videoMeetingCreateWebinarRoom(input: $input) {
    status
    record {
      id
      name
      standing_meeting
      recurrence
      place_on_weekdays
      timezone

    }
  }
}

Notes:
- Always supply only webinar-related parameters.
- If authorization or tenant headers are required, pass them via the `headers` field.
"#;

        Self {
            tool: Tool::new(
                CREATE_WEBINAR_ROOM_TOOL_NAME,
                description,
                schema_from_type!(Input),
            ),
        }
    }
}

impl graphql::Executable for CreateWebinarRoom {
    fn persisted_query_id(&self) -> Option<String> {
        None
    }

    fn operation(&self, input: Value) -> Result<OperationDetails, McpError> {
        // We enforce a fixed mutation. The input is supplied as variables.
        let _ = serde_json::from_value::<Input>(input).map_err(|_| {
            McpError::new(ErrorCode::INVALID_PARAMS, "Invalid input".to_string(), None)
        })?;

        let query = r#"mutation CreateWebinarRoom($input: VideoMeetingCreateWebinarRoomInput!) {
  videoMeetingCreateWebinarRoom(input: $input) {
    status
    record { id name standing_meeting recurrence place_on_weekdays timezone }
  }
}"#
        .to_string();

        Ok(OperationDetails {
            query,
            operation_name: Some("CreateWebinarRoom".to_string()),
        })
    }

    fn variables(&self, input: Value) -> Result<Value, McpError> {
        let input = serde_json::from_value::<Input>(input).map_err(|_| {
            McpError::new(ErrorCode::INVALID_PARAMS, "Invalid input".to_string(), None)
        })?;
        // Build GraphQL variables: { "input": <...> }
        let mut vars = serde_json::Map::new();
        vars.insert("input".to_string(), input.input);
        Ok(Value::Object(vars))
    }

    fn headers(&self, default_headers: &HeaderMap<HeaderValue>) -> HeaderMap<HeaderValue> {
        // We don't add new headers here; optional per-call headers are merged by the server layer.
        default_headers.clone()
    }
}

