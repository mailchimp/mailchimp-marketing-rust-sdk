// Copyright © 2026 Intuit Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0

pub use crate::prelude::*;

/// The hours an Automation workflow can send.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AutomationWorkflowTriggerSettingsRuntimeHours {
    /// When to send the Automation email.
    pub r#type: AutomationWorkflowTriggerSettingsRuntimeHoursType,
}

impl AutomationWorkflowTriggerSettingsRuntimeHours {
    pub fn builder() -> AutomationWorkflowTriggerSettingsRuntimeHoursBuilder {
        <AutomationWorkflowTriggerSettingsRuntimeHoursBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AutomationWorkflowTriggerSettingsRuntimeHoursBuilder {
    r#type: Option<AutomationWorkflowTriggerSettingsRuntimeHoursType>,
}

impl AutomationWorkflowTriggerSettingsRuntimeHoursBuilder {
    pub fn r#type(mut self, value: AutomationWorkflowTriggerSettingsRuntimeHoursType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AutomationWorkflowTriggerSettingsRuntimeHours`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](AutomationWorkflowTriggerSettingsRuntimeHoursBuilder::r#type)
    pub fn build(self) -> Result<AutomationWorkflowTriggerSettingsRuntimeHours, BuildError> {
        Ok(AutomationWorkflowTriggerSettingsRuntimeHours {
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
