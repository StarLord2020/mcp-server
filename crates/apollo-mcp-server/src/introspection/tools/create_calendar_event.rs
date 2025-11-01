//! Tool for creating calendar events via GraphQL.
//!
//! This tool executes only the mutation `create_calendar_event`
//! and handles proper category selection (category_id from metadata options).

use crate::errors::McpError;
use crate::operations::{MutationMode, operation_defs, operation_name};
use crate::{
    graphql::{self, OperationDetails},
    schema_from_type,
};
use reqwest::header::{HeaderMap, HeaderValue};
use rmcp::model::{ErrorCode, Tool};
use rmcp::schemars::JsonSchema;
use rmcp::serde_json::Value;
use rmcp::{schemars, serde_json};
use serde::Deserialize;

/// The tool name for calendar event creation.
pub const CREATE_CALENDAR_EVENT_TOOL_NAME: &str = "create_calendar_event";

#[derive(Clone)]
pub struct CreateCalendarEvent {
    pub tool: Tool,
    mutation_mode: MutationMode,
}

/// Input for the `create_calendar_event` tool.
#[derive(JsonSchema, Deserialize)]
pub struct Input {
    /// The GraphQL mutation string.
    query: String,

    /// GraphQL variables (JSON object or stringified JSON).
    /// Example:
    /// {
    ///   "input": {
    ///     "title": "Выходной",
    ///     "start_at": "2025-11-03T00:00:00Z",
    ///     "end_at": "2025-11-03T23:59:00Z",
    ///     "category_id": "9182736455647382910"
    ///   }
    /// }
    #[schemars(schema_with = "String::json_schema", default)]
    variables: Option<Value>,
}

impl CreateCalendarEvent {
    pub fn new() -> Self {
        Self {
            mutation_mode: MutationMode::All,
            tool: Tool::new(
                CREATE_CALENDAR_EVENT_TOOL_NAME,
                r#"
Создаёт событие календаря через GraphQL. Инструмент предназначен ИСКЛЮЧИТЕЛЬНО для вызова мутации календаря.

Шаги, которые должен выполнить помощник:
1) Получить метаданные типа “calendar”, чтобы выбрать корректную категорию:

Запрос (typesShortList):
```graphql
query typesShortList($perPage: Int!, $page: Int!, $where: PaginatorWhere, $orderBy: PaginatorOrderBy) {
  types(perPage: $perPage, page: $page, where: $where, orderBy: $orderBy) {
    data {
      id
      name
      properties {
        id
        name
        meta
        __typename
      }
      __typename
    }
  }
}
```

Переменные:
```json
{
  "page": 1,
  "perPage": 100,
  "where": { "column": "name", "operator": "EQ", "value": "calendar" }
}
```

2) В ответе найти свойство с `name = "category"` и из его `meta.options` выбрать нужную категорию.
   Поля опций: `id`, `label`, `order`, `color`, `systemValue`. Для мутации далее используется `id` выбранной опции.

3) Создать событие календаря через мутацию. Пример корректной мутации и формы данных:

Мутация:
```graphql
mutation CreateCalendarEvent($input: create_calendar_input!) {
  create_calendar(input: $input) {
    status
    record {
      id
      name
      start_date { date time }
      end_date { date time }
      created_at
    }
  }
}
```

Пример переменных:
```json
{
  "input": {
    "name": "Рабочий день",
    "start_date": { "date": "30.10.2025", "time": "17:30:00" },
    "end_date":   { "date": "30.10.2025", "time": "18:30:00" },
    "all_day": true,
    "category": "<ID из meta.options>"
  }
}
```

Подсказки:
- Сначала всегда подтягивайте список опций категории из метаданных типа “calendar”, затем подставляйте нужный `id` в поле `category`.
- Формат даты/времени в примере — ориентировочный, используйте фактический формат, ожидаемый API.
- В этот инструмент передавайте:
  - `query` — текст GraphQL мутации (как в примере CreateCalendarEvent)
  - `variables` — JSON переменные с объектом `input`
"#,
                schema_from_type!(Input),
            ),
        }
    }
}

impl graphql::Executable for CreateCalendarEvent {
    fn persisted_query_id(&self) -> Option<String> {
        None
    }

    fn operation(&self, input: Value) -> Result<OperationDetails, McpError> {
        let input = serde_json::from_value::<Input>(input).map_err(|_| {
            McpError::new(ErrorCode::INVALID_PARAMS, "Invalid input".to_string(), None)
        })?;

        // Validate it's a mutation and can be executed under current policy
        let (_, operation_def, source_path) =
            operation_defs(&input.query, self.mutation_mode == MutationMode::All, None)
                .map_err(|e| McpError::new(ErrorCode::INVALID_PARAMS, e.to_string(), None))?
                .ok_or_else(|| {
                    McpError::new(
                        ErrorCode::INVALID_PARAMS,
                        "Invalid operation type".to_string(),
                        None,
                    )
                })?;

        Ok(OperationDetails {
            query: input.query,
            operation_name: operation_name(&operation_def, source_path).ok(),
        })
    }

    fn variables(&self, input: Value) -> Result<Value, McpError> {
        let input = serde_json::from_value::<Input>(input).map_err(|_| {
            McpError::new(ErrorCode::INVALID_PARAMS, "Invalid input".to_string(), None)
        })?;
        match input.variables {
            None => Ok(Value::Null),
            Some(Value::Null) => Ok(Value::Null),
            Some(Value::String(s)) => serde_json::from_str(&s).map_err(|_| {
                McpError::new(ErrorCode::INVALID_PARAMS, "Invalid input".to_string(), None)
            }),
            Some(obj) if obj.is_object() => Ok(obj),
            _ => Err(McpError::new(
                ErrorCode::INVALID_PARAMS,
                "Invalid input".to_string(),
                None,
            )),
        }
    }

    fn headers(&self, default_headers: &HeaderMap<HeaderValue>) -> HeaderMap<HeaderValue> {
        default_headers.clone()
    }
}
