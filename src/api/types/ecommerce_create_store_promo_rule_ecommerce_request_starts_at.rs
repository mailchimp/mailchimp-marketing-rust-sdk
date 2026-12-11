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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CreateStorePromoRuleEcommerceRequestStartsAt {
    CreateStorePromoRuleEcommerceRequestStartsAtZero(
        CreateStorePromoRuleEcommerceRequestStartsAtZero,
    ),

    CreateStorePromoRuleEcommerceRequestStartsAtOne(
        CreateStorePromoRuleEcommerceRequestStartsAtOne,
    ),
}

impl CreateStorePromoRuleEcommerceRequestStartsAt {
    pub fn is_create_store_promo_rule_ecommerce_request_starts_at_zero(&self) -> bool {
        matches!(
            self,
            Self::CreateStorePromoRuleEcommerceRequestStartsAtZero(_)
        )
    }

    pub fn is_create_store_promo_rule_ecommerce_request_starts_at_one(&self) -> bool {
        matches!(
            self,
            Self::CreateStorePromoRuleEcommerceRequestStartsAtOne(_)
        )
    }

    pub fn as_create_store_promo_rule_ecommerce_request_starts_at_zero(
        &self,
    ) -> Option<&CreateStorePromoRuleEcommerceRequestStartsAtZero> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestStartsAtZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_store_promo_rule_ecommerce_request_starts_at_zero(
        self,
    ) -> Option<CreateStorePromoRuleEcommerceRequestStartsAtZero> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestStartsAtZero(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_create_store_promo_rule_ecommerce_request_starts_at_one(
        &self,
    ) -> Option<&CreateStorePromoRuleEcommerceRequestStartsAtOne> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestStartsAtOne(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_store_promo_rule_ecommerce_request_starts_at_one(
        self,
    ) -> Option<CreateStorePromoRuleEcommerceRequestStartsAtOne> {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestStartsAtOne(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CreateStorePromoRuleEcommerceRequestStartsAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateStorePromoRuleEcommerceRequestStartsAtZero(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::CreateStorePromoRuleEcommerceRequestStartsAtOne(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
