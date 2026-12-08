/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
/**Access key provides limited access to an account. Each access key belongs to some account and
is identified by a unique (within the account) public key. One account may have large number of
access keys. Access keys allow to act on behalf of the account by restricting transactions
that can be issued.
`account_id,public_key` is a key in the state*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccessKey {
    /**Nonce for this access key, used for tx nonce generation. When access key is created, nonce
is set to `block_height * 1e6 - 1` (`(block_height - 1) * 1e6` before protocol version 89)
to avoid tx hash collision on access key re-creation.
See <https://github.com/near/nearcore/issues/3779> for more details.*/
    pub nonce: u64,
    ///Defines permissions for this access key.
    pub permission: AccessKeyPermission,
}
///Describes the cost of creating an access key.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccessKeyCreationConfigView {
    ///Base cost of creating a full access access-key.
    pub full_access_cost: Fee,
    ///Base cost of creating an access-key restricted to specific functions.
    pub function_call_cost: Fee,
    ///Cost per byte of method_names of creating a restricted access-key.
    pub function_call_cost_per_byte: Fee,
}
/**Describes information about an access key including its on-trie
identifier. For ed25519/secp256k1 access keys the `public_key` field
is the full public key (string form unchanged from before); for
ML-DSA-65 access keys it is a `ml-dsa-65-hash:...` SHA3-256 digest
(the full pubkey is not stored on-chain).*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccessKeyInfoView {
    pub access_key: AccessKeyView,
    pub public_key: PublicKeyHandle,
}
///Defines permissions for AccessKey
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccessKeyPermission {
    FunctionCall(FunctionCallPermission),
    /**Grants full access to the account.
NOTE: It's used to replace account-level public keys.*/
    FullAccess,
    /**Gas key with limited permission to make transactions with FunctionCallActions
Gas keys are a kind of access keys with a prepaid balance to pay for gas.*/
    GasKeyFunctionCall(GasKeyInfo, FunctionCallPermission),
    /**Gas key with full access to the account.
Gas keys are a kind of access keys with a prepaid balance to pay for gas.*/
    GasKeyFullAccess(GasKeyInfo),
}
impl ::std::convert::From<FunctionCallPermission> for AccessKeyPermission {
    fn from(value: FunctionCallPermission) -> Self {
        Self::FunctionCall(value)
    }
}
impl ::std::convert::From<(GasKeyInfo, FunctionCallPermission)> for AccessKeyPermission {
    fn from(value: (GasKeyInfo, FunctionCallPermission)) -> Self {
        Self::GasKeyFunctionCall(value.0, value.1)
    }
}
impl ::std::convert::From<GasKeyInfo> for AccessKeyPermission {
    fn from(value: GasKeyInfo) -> Self {
        Self::GasKeyFullAccess(value)
    }
}
///Describes the permission scope for an access key. Whether it is a function call or a full access key.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccessKeyPermissionView {
    FullAccess,
    FunctionCall {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        allowance: ::std::option::Option<NearToken>,
        method_names: ::std::vec::Vec<::std::string::String>,
        receiver_id: ::std::string::String,
    },
    GasKeyFunctionCall {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        allowance: ::std::option::Option<NearToken>,
        balance: NearToken,
        method_names: ::std::vec::Vec<::std::string::String>,
        num_nonces: u16,
        receiver_id: ::std::string::String,
    },
    GasKeyFullAccess { balance: NearToken, num_nonces: u16 },
}
///Describes access key permission scope and nonce.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccessKeyView {
    ///Current nonce; each transaction signed with this key must use a strictly greater value.
    pub nonce: u64,
    ///Access scope: full access, or a function-call permission with an optional allowance and method/receiver limits.
    pub permission: AccessKeyPermissionView,
}
/**RPC view of a non-empty [`AccountContract`]. The `AccountContract::None`
variant is represented externally as a JSON `null` via `Option`, so this
enum only carries the three "contract is present" cases. Serializes as
an externally-tagged object:

- `Local(hash)` → `{"local": "<CryptoHash>"}`
- `GlobalHash(hash)` → `{"global_hash": "<CryptoHash>"}`
- `GlobalAccountId(id)` → `{"global_account_id": "<AccountId>"}`

Mirrors [`AccountContract`] 1:1 (minus `None`) so consumers can preserve
the distinction between a global-by-hash and global-by-account contract
without descending into a nested identifier.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AccountContractView {
    #[serde(rename = "local")]
    Local(CryptoHash),
    #[serde(rename = "global_hash")]
    GlobalHash(CryptoHash),
    #[serde(rename = "global_account_id")]
    GlobalAccountId(AccountId),
}
impl ::std::convert::From<AccountId> for AccountContractView {
    fn from(value: AccountId) -> Self {
        Self::GlobalAccountId(value)
    }
}
///The structure describes configuration for creation of new accounts.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccountCreationConfigView {
    ///The minimum length of the top-level account ID that is allowed to be created by any account.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_allowed_top_level_account_length: ::std::option::Option<u8>,
    /**The account ID of the account registrar. This account ID allowed to create top-level
accounts of any valid length.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub registrar_account_id: ::std::option::Option<AccountId>,
}
impl ::std::default::Default for AccountCreationConfigView {
    fn default() -> Self {
        Self {
            min_allowed_top_level_account_length: Default::default(),
            registrar_account_id: Default::default(),
        }
    }
}
/**AccountData is a piece of global state that a validator
signs and broadcasts to the network.

It is essentially the data that a validator wants to share with the network.
All the nodes in the network are collecting the account data
broadcasted by the validators.
Since the number of the validators is bounded and their
identity is known (and the maximal size of allowed AccountData is bounded)
the global state that is distributed in the form of AccountData is bounded
as well.
Find more information in the docs [here](https://github.com/near/nearcore/blob/560f7fc8f4b3106e0d5d46050688610b1f104ac6/chain/client/src/client.rs#L2232)*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccountDataView {
    ///Account key of the validator signing this AccountData.
    pub account_key: PublicKey,
    ///ID of the node that handles the account key (aka validator key).
    pub peer_id: PublicKey,
    /**Proxy nodes that are directly connected to the validator node
(this list may include the validator node itself).
TIER1 nodes should connect to one of the proxies to sent TIER1
messages to the validator.*/
    pub proxies: ::std::vec::Vec<Tier1ProxyView>,
    ///UTC timestamp of when the AccountData has been signed.
    pub timestamp: ::std::string::String,
}
/**NEAR Account Identifier.

This is a unique, syntactically valid, human-readable account identifier on the NEAR network.

[See the crate-level docs for information about validation.](index.html#account-id-rules)

Also see [Error kind precedence](AccountId#error-kind-precedence).

## Examples

```ignore
use near_account_id::AccountId;

let alice: AccountId = "alice.near".parse().unwrap();

assert!("ƒelicia.near".parse::<AccountId>().is_err()); // (ƒ is not f)
```*/
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct AccountId(pub ::std::string::String);
impl ::std::ops::Deref for AccountId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<AccountId> for ::std::string::String {
    fn from(value: AccountId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for AccountId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for AccountId {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for AccountId {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///Account info for validators
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccountInfo {
    pub account_id: AccountId,
    pub amount: NearToken,
    pub public_key: PublicKey,
}
/**Whether an account's state has been installed.

Only universal accounts can be uninitialized: they come into existence when
a transfer funds a `0u` id whose state init has not been applied yet. A
deterministic `0s` account waiting for its state init is an ordinary V1
account with no contract, not this.*/
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum AccountState {
    #[serde(rename = "initialized")]
    Initialized,
    #[serde(rename = "uninitialized")]
    Uninitialized,
}
impl ::std::fmt::Display for AccountState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Initialized => f.write_str("initialized"),
            Self::Uninitialized => f.write_str("uninitialized"),
        }
    }
}
impl ::std::str::FromStr for AccountState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "initialized" => Ok(Self::Initialized),
            "uninitialized" => Ok(Self::Uninitialized),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for AccountState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for AccountState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for AccountState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Account ID with its public key.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccountWithPublicKey {
    pub account_id: AccountId,
    pub public_key: PublicKey,
}
///Describes the cost of creating a specific action, `Action`. Includes all variants.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ActionCreationConfigView {
    ///Base cost of adding a key.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub add_key_cost: ::std::option::Option<AccessKeyCreationConfigView>,
    ///Base cost of creating an account.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub create_account_cost: ::std::option::Option<Fee>,
    /**Base cost for processing a delegate action.

This is on top of the costs for the actions inside the delegate action.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub delegate_cost: ::std::option::Option<Fee>,
    ///Base cost of deleting an account.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub delete_account_cost: ::std::option::Option<Fee>,
    ///Base cost of deleting a key.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub delete_key_cost: ::std::option::Option<Fee>,
    ///Base cost of deploying a contract.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub deploy_contract_cost: ::std::option::Option<Fee>,
    ///Cost per byte of deploying a contract.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub deploy_contract_cost_per_byte: ::std::option::Option<Fee>,
    ///Base cost of calling a function.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub function_call_cost: ::std::option::Option<Fee>,
    ///Cost per byte of method name and arguments of calling a function.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub function_call_cost_per_byte: ::std::option::Option<Fee>,
    ///Base cost of staking.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub stake_cost: ::std::option::Option<Fee>,
    ///Base cost of making a transfer.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub transfer_cost: ::std::option::Option<Fee>,
}
impl ::std::default::Default for ActionCreationConfigView {
    fn default() -> Self {
        Self {
            add_key_cost: Default::default(),
            create_account_cost: Default::default(),
            delegate_cost: Default::default(),
            delete_account_cost: Default::default(),
            delete_key_cost: Default::default(),
            deploy_contract_cost: Default::default(),
            deploy_contract_cost_per_byte: Default::default(),
            function_call_cost: Default::default(),
            function_call_cost_per_byte: Default::default(),
            stake_cost: Default::default(),
            transfer_cost: Default::default(),
        }
    }
}
///An error happened during Action execution
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ActionError {
    /**Index of the failed action in the transaction.
Action index is not defined if ActionError.kind is `ActionErrorKind::LackBalanceForState`*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<u64>,
    ///The kind of ActionError happened
    pub kind: ActionErrorKind,
}
///`ActionErrorKind`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ActionErrorKind {
    ///Happens when CreateAccount action tries to create an account with account_id which is already exists in the storage
    AccountAlreadyExists { account_id: AccountId },
    ///Happens when TX receiver_id doesn't exist (but action is not Action::CreateAccount)
    AccountDoesNotExist { account_id: AccountId },
    ///A top-level account ID can only be created by registrar.
    CreateAccountOnlyByRegistrar {
        account_id: AccountId,
        predecessor_id: AccountId,
        registrar_account_id: AccountId,
    },
    ///A newly created account must be under a namespace of the creator account
    CreateAccountNotAllowed { account_id: AccountId, predecessor_id: AccountId },
    /**Administrative actions like `DeployContract`, `Stake`, `AddKey`, `DeleteKey`. can be proceed only if sender=receiver
or the first TX action is a `CreateAccount` action*/
    ActorNoPermission { account_id: AccountId, actor_id: AccountId },
    ///Account tries to remove an access key that doesn't exist
    DeleteKeyDoesNotExist { account_id: AccountId, public_key: PublicKey },
    ///The public key is already used for an existing access key
    AddKeyAlreadyExists { account_id: AccountId, public_key: PublicKey },
    ///Account is staking and can not be deleted
    DeleteAccountStaking { account_id: AccountId },
    ///ActionReceipt can't be completed, because the remaining balance will not be enough to cover storage.
    LackBalanceForState {
        ///An account which needs balance
        account_id: AccountId,
        ///Balance required to complete an action.
        amount: NearToken,
    },
    ///Account is not yet staked, but tries to unstake
    TriesToUnstake { account_id: AccountId },
    ///The account doesn't have enough balance to increase the stake.
    TriesToStake {
        account_id: AccountId,
        balance: NearToken,
        locked: NearToken,
        stake: NearToken,
    },
    InsufficientStake {
        account_id: AccountId,
        minimum_stake: NearToken,
        stake: NearToken,
    },
    ///An error occurred during a `FunctionCall` Action, parameter is debug message.
    FunctionCallError(FunctionCallError),
    /**Error occurs when a new `ActionReceipt` created by the `FunctionCall` action fails
receipt validation.*/
    NewReceiptValidationError(ReceiptValidationError),
    /**Error occurs when a `CreateAccount` action is called on a NEAR-implicit or ETH-implicit account.
See NEAR-implicit account creation NEP: <https://github.com/nearprotocol/NEPs/pull/71>.
Also, see ETH-implicit account creation NEP: <https://github.com/near/NEPs/issues/518>.

TODO(#8598): This error is named very poorly. A better name would be
`OnlyNamedAccountCreationAllowed`.*/
    OnlyImplicitAccountCreationAllowed { account_id: AccountId },
    ///Delete account whose state is large is temporarily banned.
    DeleteAccountWithLargeState { account_id: AccountId },
    ///Signature does not match the provided actions and given signer public key.
    DelegateActionInvalidSignature,
    ///Receiver of the transaction doesn't match Sender of the delegate action
    DelegateActionSenderDoesNotMatchTxReceiver {
        receiver_id: AccountId,
        sender_id: AccountId,
    },
    ///Delegate action has expired. `max_block_height` is less than actual block height.
    DelegateActionExpired,
    ///The given public key doesn't exist for Sender account
    DelegateActionAccessKeyError(InvalidAccessKeyError),
    ///DelegateAction nonce must be greater sender[public_key].nonce
    DelegateActionInvalidNonce { ak_nonce: u64, delegate_nonce: u64 },
    ///DelegateAction nonce is larger than the upper bound given by the block height
    DelegateActionNonceTooLarge { delegate_nonce: u64, upper_bound: u64 },
    GlobalContractDoesNotExist { identifier: GlobalContractIdentifier },
    ///Gas key does not exist for the specified public key
    GasKeyDoesNotExist { account_id: AccountId, public_key: PublicKey },
    ///Gas key does not have sufficient balance for the requested withdrawal
    InsufficientGasKeyBalance {
        account_id: AccountId,
        balance: NearToken,
        public_key: PublicKey,
        required: NearToken,
    },
    ///Gas key balance is too high to burn during deletion
    GasKeyBalanceTooHigh {
        account_id: AccountId,
        balance: NearToken,
        ///Set for DeleteKey (specific key), None for DeleteAccount (aggregate)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        public_key: ::std::option::Option<PublicKey>,
    },
    ///DelegateAction nonce index is outside the gas key's nonce range
    DelegateActionInvalidNonceIndex { nonce_index: u16, num_nonces: u16 },
    /**The combined size of the resolved promise inputs (the `DataReceipt`s
referenced by the receipt's `input_data_ids`) exceeded the limit.*/
    TotalPromiseInputSizeExceeded { limit: u64, size: u64 },
    /**The receipt recorded more storage proof than
`per_receipt_storage_proof_size_limit` allows.*/
    ReceiptStorageProofSizeExceeded { limit: u64 },
    /**The bytes of a `UniversalStateInit` action are not the canonical borsh of a
state init. Action validation rejects such an action before it runs, so this
only fires if that check was bypassed.*/
    MalformedUniversalStateInit,
    /**The action needs a set-up account, but the receiver is an uninitialized
universal account. Distinct from `AccountDoesNotExist`: the account is
there, it just has no access keys, code or data yet.*/
    AccountNotInitialized { account_id: AccountId },
    /**A `FunctionCall` action called the method reserved for external contract calls.
That method only runs in an external call or a view call.*/
    ReservedMethodName { method_name: ::std::string::String },
    /**The actions in the receipt removed more gas key nonces than
`max_gas_key_nonces_removed_per_receipt` allows.*/
    TotalNumberOfGasKeyNoncesRemovedExceeded { limit: u64, number_of_nonces: u64 },
}
impl ::std::convert::From<FunctionCallError> for ActionErrorKind {
    fn from(value: FunctionCallError) -> Self {
        Self::FunctionCallError(value)
    }
}
impl ::std::convert::From<ReceiptValidationError> for ActionErrorKind {
    fn from(value: ReceiptValidationError) -> Self {
        Self::NewReceiptValidationError(value)
    }
}
impl ::std::convert::From<InvalidAccessKeyError> for ActionErrorKind {
    fn from(value: InvalidAccessKeyError) -> Self {
        Self::DelegateActionAccessKeyError(value)
    }
}
///`ActionView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ActionView {
    CreateAccount,
    DeployContract { code: ::std::string::String },
    FunctionCall {
        args: FunctionArgs,
        deposit: NearToken,
        gas: NearGas,
        method_name: ::std::string::String,
    },
    Transfer { deposit: NearToken },
    Stake { public_key: PublicKey, stake: NearToken },
    AddKey { access_key: AccessKeyView, public_key: PublicKey },
    DeleteKey { public_key: PublicKey },
    DeleteAccount { beneficiary_id: AccountId },
    Delegate { delegate_action: DelegateAction, signature: Signature },
    DelegateV2 { delegate_action: VersionedDelegateActionPayload, signature: Signature },
    DeployGlobalContract { code: ::std::string::String },
    DeployGlobalContractByAccountId { code: ::std::string::String },
    UseGlobalContract { code_hash: CryptoHash },
    UseGlobalContractByAccountId { account_id: AccountId },
    DeterministicStateInit {
        code: GlobalContractIdentifierView,
        data: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        deposit: NearToken,
    },
    TransferToGasKey { deposit: NearToken, public_key: PublicKey },
    WithdrawFromGasKey { amount: NearToken, public_key: PublicKey },
    UniversalStateInit { deposit: NearToken, state_init: RawStateInit },
}
///Describes the error for validating a list of actions.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ActionsValidationError {
    ///The delete action must be a final action in transaction
    DeleteActionMustBeFinal,
    ///The total prepaid gas (for all given actions) exceeded the limit.
    TotalPrepaidGasExceeded { limit: NearGas, total_prepaid_gas: NearGas },
    ///The number of actions exceeded the given limit.
    TotalNumberOfActionsExceeded { limit: u64, total_number_of_actions: u64 },
    ///The total number of bytes of the method names exceeded the limit in a Add Key action.
    AddKeyMethodNamesNumberOfBytesExceeded { limit: u64, total_number_of_bytes: u64 },
    ///The length of some method name exceeded the limit in a Add Key action.
    AddKeyMethodNameLengthExceeded { length: u64, limit: u64 },
    ///Integer overflow during a compute.
    IntegerOverflow,
    ///Invalid account ID.
    InvalidAccountId { account_id: ::std::string::String },
    ///The size of the contract code exceeded the limit in a DeployContract action.
    ContractSizeExceeded { limit: u64, size: u64 },
    ///The length of the method name exceeded the limit in a Function Call action.
    FunctionCallMethodNameLengthExceeded { length: u64, limit: u64 },
    ///The length of the arguments exceeded the limit in a Function Call action.
    FunctionCallArgumentsLengthExceeded { length: u64, limit: u64 },
    ///An attempt to stake with a public key that is not convertible to ristretto.
    UnsuitableStakingKey { public_key: PublicKey },
    ///The attached amount of gas in a FunctionCall action has to be a positive number.
    FunctionCallZeroAttachedGas,
    ///There should be the only one DelegateAction
    DelegateActionMustBeOnlyOne,
    /**The transaction includes a feature that the current protocol version
does not support.

Note: we stringify the protocol feature name instead of using
`ProtocolFeature` here because we don't want to leak the internals of
that type into observable borsh serialization.*/
    UnsupportedProtocolFeature { protocol_feature: ::std::string::String, version: u32 },
    InvalidDeterministicStateInitReceiver {
        derived_id: AccountId,
        receiver_id: AccountId,
    },
    DeterministicStateInitKeyLengthExceeded { length: u64, limit: u64 },
    DeterministicStateInitValueLengthExceeded { length: u64, limit: u64 },
    GasKeyInvalidNumNonces { limit: u16, requested_nonces: u16 },
    AddGasKeyWithNonZeroBalance { balance: NearToken },
    ///Gas keys with FunctionCall permission cannot have an allowance set.
    GasKeyFunctionCallAllowanceNotAllowed,
    /**The combined number of `DeployContract` and `DeployGlobalContract`
actions in one receipt exceeded the limit.*/
    TotalNumberOfDeployActionsExceeded { limit: u64, number_of_deploy_actions: u64 },
    ///The method name in a FunctionCall action must not be empty.
    FunctionCallEmptyMethodName,
    /**The receiver id of a `UniversalStateInit` action does not match the id
derived from its state init.*/
    InvalidUniversalStateInitReceiver { derived_id: AccountId, receiver_id: AccountId },
    ///A storage key in a `UniversalStateInit` state init exceeds the limit.
    UniversalStateInitKeyLengthExceeded { length: u64, limit: u64 },
    ///A storage value in a `UniversalStateInit` state init exceeds the limit.
    UniversalStateInitValueLengthExceeded { length: u64, limit: u64 },
    /**The bytes in `RawStateInit` do not decode into `UniversalStateInit`, or they are not the
canonical representation of the struct.*/
    MalformedUniversalStateInit,
    /**The transaction includes a feature that was removed at or before the
current protocol version. The counterpart of
`UnsupportedProtocolFeature`, which covers features not yet available.*/
    RemovedProtocolFeature { protocol_feature: ::std::string::String, version: u32 },
    ///A `WithdrawFromGasKey` action must not be nested inside a delegate action.
    WithdrawFromGasKeyNotAllowedInDelegate,
    /**The state-init actions in one receipt commit to more access keys in total
than allowed.*/
    TotalNumberOfStateInitKeysExceeded { limit: u64, number_of_keys: u64 },
    /**The state-init actions in one receipt carry more storage entries in total
than allowed.*/
    TotalNumberOfStateInitEntriesExceeded { limit: u64, number_of_entries: u64 },
    ///A transfer to a universal account while transfers to them are banned.
    TransferToUniversalAccountNotAllowed { account_id: AccountId },
    /**The `AddKey` actions in one receipt add more gas key nonces in total than
allowed.*/
    TotalNumberOfGasKeyNoncesAddedExceeded { limit: u64, number_of_nonces: u64 },
}
///An action that adds key with public key associated
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AddKeyAction {
    ///An access key with the permission
    pub access_key: AccessKey,
    ///A public key which will be associated with an access_key
    pub public_key: PublicKey,
}
/**What authorized a chain of receipts: an access key that signed a transaction, or an
external call its contract accepted.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AuthorizationContext {
    ExternalContractCall,
    AccessKey(PublicKey),
}
impl ::std::convert::From<PublicKey> for AuthorizationContext {
    fn from(value: PublicKey) -> Self {
        Self::AccessKey(value)
    }
}
/**`BandwidthRequest` describes the size of receipts that a shard would like to send to another shard.
When a shard wants to send a lot of receipts to another shard, it needs to create a request and wait
for a bandwidth grant from the bandwidth scheduler.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BandwidthRequest {
    ///Bitmap which describes what values of bandwidth are requested.
    pub requested_values_bitmap: BandwidthRequestBitmap,
    ///Requesting bandwidth to this shard.
    pub to_shard: u16,
}
/**Bitmap which describes which values from the predefined list are being requested.
The nth bit is set to 1 when the nth value from the list is being requested.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BandwidthRequestBitmap {
    pub data: [u8; 5usize],
}
/**A list of shard's bandwidth requests.
Describes how much the shard would like to send to other shards.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BandwidthRequests {
    V1(BandwidthRequestsV1),
}
impl ::std::convert::From<BandwidthRequestsV1> for BandwidthRequests {
    fn from(value: BandwidthRequestsV1) -> Self {
        Self::V1(value)
    }
}
///Version 1 of [`BandwidthRequest`].
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BandwidthRequestsV1 {
    pub requests: ::std::vec::Vec<BandwidthRequest>,
}
///A part of a state for the current head of a light client. More info [here](https://nomicon.io/ChainSpec/LightClient).
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BlockHeaderInnerLiteView {
    ///The merkle root of all the block hashes
    pub block_merkle_root: CryptoHash,
    /**Merkle root over the block's certified chunk execution results.
`None` for pre-spice headers.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_execution_root: ::std::option::Option<CryptoHash>,
    ///The epoch to which the block that is the current known head belongs
    pub epoch_id: CryptoHash,
    pub height: u64,
    ///The hash of the block producers set for the next epoch
    pub next_bp_hash: CryptoHash,
    ///The epoch that will follow the current epoch
    pub next_epoch_id: CryptoHash,
    pub outcome_root: CryptoHash,
    pub prev_state_root: CryptoHash,
    ///Legacy json number. Should not be used.
    pub timestamp: u64,
    pub timestamp_nanosec: ::std::string::String,
}
///Contains main info about the block.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BlockHeaderView {
    pub approvals: ::std::vec::Vec<::std::option::Option<Signature>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_body_hash: ::std::option::Option<CryptoHash>,
    pub block_merkle_root: CryptoHash,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_ordinal: ::std::option::Option<u64>,
    pub challenges_result: ::std::vec::Vec<SlashedValidator>,
    pub challenges_root: CryptoHash,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_endorsements: ::std::option::Option<::std::vec::Vec<::std::vec::Vec<u8>>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_execution_root: ::std::option::Option<CryptoHash>,
    pub chunk_headers_root: CryptoHash,
    pub chunk_mask: ::std::vec::Vec<bool>,
    pub chunk_receipts_root: CryptoHash,
    pub chunk_tx_root: CryptoHash,
    pub chunks_included: u64,
    pub epoch_id: CryptoHash,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub epoch_sync_data_hash: ::std::option::Option<CryptoHash>,
    pub gas_price: NearToken,
    pub hash: CryptoHash,
    pub height: u64,
    pub last_ds_final_block: CryptoHash,
    pub last_final_block: CryptoHash,
    pub latest_protocol_version: u32,
    pub next_bp_hash: CryptoHash,
    pub next_epoch_id: CryptoHash,
    pub outcome_root: CryptoHash,
    ///The hash of the previous Block
    pub prev_hash: CryptoHash,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub prev_height: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub prev_last_certified_block_epoch_id: ::std::option::Option<EpochId>,
    pub prev_state_root: CryptoHash,
    pub random_value: CryptoHash,
    ///TODO(2271): deprecated.
    #[serde(default = "defaults::block_header_view_rent_paid")]
    pub rent_paid: NearToken,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shard_split: ::std::option::Option<(ShardId, AccountId)>,
    ///Signature of the block producer.
    pub signature: Signature,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub spice_chunk_endorsement_stats: ::std::option::Option<
        ::std::vec::Vec<SpiceChunkEndorsementStats>,
    >,
    ///Legacy json number. Should not be used.
    pub timestamp: u64,
    pub timestamp_nanosec: ::std::string::String,
    pub total_supply: NearToken,
    pub validator_proposals: ::std::vec::Vec<ValidatorStakeView>,
    ///TODO(2271): deprecated.
    #[serde(default = "defaults::block_header_view_validator_reward")]
    pub validator_reward: NearToken,
}
///`BlockHeightRange`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BlockHeightRange {
    pub end: u64,
    pub start: u64,
}
///`BlockHeightRanges`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct BlockHeightRanges(pub ::std::vec::Vec<BlockHeightRange>);
impl ::std::ops::Deref for BlockHeightRanges {
    type Target = ::std::vec::Vec<BlockHeightRange>;
    fn deref(&self) -> &::std::vec::Vec<BlockHeightRange> {
        &self.0
    }
}
impl ::std::convert::From<BlockHeightRanges> for ::std::vec::Vec<BlockHeightRange> {
    fn from(value: BlockHeightRanges) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<BlockHeightRange>> for BlockHeightRanges {
    fn from(value: ::std::vec::Vec<BlockHeightRange>) -> Self {
        Self(value)
    }
}
///`BlockId`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BlockId {
    BlockHeight(u64),
    CryptoHash(CryptoHash),
}
impl ::std::fmt::Display for BlockId {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::BlockHeight(x) => x.fmt(f),
            Self::CryptoHash(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<u64> for BlockId {
    fn from(value: u64) -> Self {
        Self::BlockHeight(value)
    }
}
impl ::std::convert::From<CryptoHash> for BlockId {
    fn from(value: CryptoHash) -> Self {
        Self::CryptoHash(value)
    }
}
///`BlockReference`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BlockReference {
    #[serde(rename = "block_id")]
    BlockId(BlockId),
    #[serde(rename = "finality")]
    Finality(Finality),
    #[serde(rename = "sync_checkpoint")]
    SyncCheckpoint(SyncCheckpoint),
}
impl ::std::convert::From<BlockId> for BlockReference {
    fn from(value: BlockId) -> Self {
        Self::BlockId(value)
    }
}
impl ::std::convert::From<Finality> for BlockReference {
    fn from(value: Finality) -> Self {
        Self::Finality(value)
    }
}
impl ::std::convert::From<SyncCheckpoint> for BlockReference {
    fn from(value: SyncCheckpoint) -> Self {
        Self::SyncCheckpoint(value)
    }
}
///Height and hash of a block
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BlockStatusView {
    pub hash: CryptoHash,
    pub height: u64,
}
///`BlockView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BlockView {
    ///The AccountId of the author of the Block
    pub author: AccountId,
    pub chunks: ::std::vec::Vec<ChunkHeaderView>,
    pub header: BlockHeaderView,
}
///Status of the [catchup](https://near.github.io/nearcore/architecture/how/sync.html#catchup) process
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CatchupStatusView {
    pub blocks_to_catchup: ::std::vec::Vec<BlockStatusView>,
    pub shard_sync_status: ::std::collections::HashMap<
        CatchupStatusViewShardSyncStatusKey,
        ::std::string::String,
    >,
    pub sync_block_hash: CryptoHash,
    pub sync_block_height: u64,
}
///`CatchupStatusViewShardSyncStatusKey`
///
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct CatchupStatusViewShardSyncStatusKey(::std::string::String);
impl ::std::ops::Deref for CatchupStatusViewShardSyncStatusKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CatchupStatusViewShardSyncStatusKey>
for ::std::string::String {
    fn from(value: CatchupStatusViewShardSyncStatusKey) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for CatchupStatusViewShardSyncStatusKey {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
        { ::regress::Regex::new("^\\d+$").unwrap() });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^\\d+$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<&str> for CatchupStatusViewShardSyncStatusKey {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String>
for CatchupStatusViewShardSyncStatusKey {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CatchupStatusViewShardSyncStatusKey {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl<'de> ::serde::Deserialize<'de> for CatchupStatusViewShardSyncStatusKey {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::string::String::deserialize(deserializer)?
            .parse()
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
/**Config for the Chunk Distribution Network feature.
This allows nodes to push and pull chunks from a central stream.
The two benefits of this approach are: (1) less request/response traffic
on the peer-to-peer network and (2) lower latency for RPC nodes indexing the chain.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ChunkDistributionNetworkConfig {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub uris: ::std::option::Option<ChunkDistributionUris>,
}
impl ::std::default::Default for ChunkDistributionNetworkConfig {
    fn default() -> Self {
        Self {
            enabled: Default::default(),
            uris: Default::default(),
        }
    }
}
///URIs for the Chunk Distribution Network feature.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ChunkDistributionUris {
    ///URI for pulling chunks from the stream.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub get: ::std::option::Option<::std::string::String>,
    ///URI for publishing chunks to the stream.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub set: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for ChunkDistributionUris {
    fn default() -> Self {
        Self {
            get: Default::default(),
            set: Default::default(),
        }
    }
}
/**An external call as a chunk holds it. Its unique id is unknown in a chunk that no block on the
canonical chain includes.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ChunkEccTransactionView {
    pub contract_id: AccountId,
    pub payload: ::std::string::String,
    ///The universal account state init the call carries.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_init: ::std::option::Option<::std::string::String>,
    /**The unique id of this copy of the call, its outcome id. `None` when no block on the
canonical chain includes the chunk.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub transaction_id: ::std::option::Option<CryptoHash>,
}
///Contains main info about the chunk.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ChunkHeaderView {
    pub balance_burnt: NearToken,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bandwidth_requests: ::std::option::Option<BandwidthRequests>,
    pub chunk_hash: CryptoHash,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub congestion_info: ::std::option::Option<CongestionInfoView>,
    pub encoded_length: u64,
    pub encoded_merkle_root: CryptoHash,
    pub gas_limit: NearGas,
    pub gas_used: NearGas,
    pub height_created: u64,
    pub height_included: u64,
    pub outcome_root: CryptoHash,
    pub outgoing_receipts_root: CryptoHash,
    pub prev_block_hash: CryptoHash,
    pub prev_state_root: CryptoHash,
    /**Proposed trie split for dynamic resharding
`None`: field missing (`ShardChunkHeaderInnerV4` or earlier)
`Some(None)`: field present, but not set (`ChunkHeaderInnerV5` or later)
`Some(Some(split))`: field present and set*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub proposed_split: ::std::option::Option<TrieSplit>,
    ///TODO(2271): deprecated.
    #[serde(default = "defaults::chunk_header_view_rent_paid")]
    pub rent_paid: NearToken,
    pub shard_id: ShardId,
    pub signature: Signature,
    pub tx_root: CryptoHash,
    pub validator_proposals: ::std::vec::Vec<ValidatorStakeView>,
    ///TODO(2271): deprecated.
    #[serde(default = "defaults::chunk_header_view_validator_reward")]
    pub validator_reward: NearToken,
}
///A transaction as a chunk holds it, written like a `TransactionEnvelopeView`.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ChunkTransactionView {
    Signed {
        actions: ::std::vec::Vec<ActionView>,
        hash: CryptoHash,
        kind: ::std::string::String,
        nonce: u64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        nonce_index: ::std::option::Option<u16>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        nonce_mode: ::std::option::Option<NonceMode>,
        ///Deprecated, retained for backward compatibility.
        #[serde(default)]
        priority_fee: u64,
        public_key: PublicKey,
        receiver_id: AccountId,
        signature: Signature,
        signer_id: AccountId,
    },
    ExternalCall {
        contract_id: AccountId,
        kind: ::std::string::String,
        payload: ::std::string::String,
        ///The universal account state init the call carries.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        state_init: ::std::option::Option<::std::string::String>,
        /**The unique id of this copy of the call, its outcome id. `None` when no block on the
canonical chain includes the chunk.*/
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        transaction_id: ::std::option::Option<CryptoHash>,
    },
}
/**Configuration for a cloud-based archival writer. If this config is present, the writer is enabled and
writes chunk-related data based on the tracked shards. This config also controls additional archival
behavior such as block data and polling interval.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CloudArchivalWriterConfig {
    ///Determines whether block-related data should be written to cloud storage.
    #[serde(default)]
    pub archive_block_data: bool,
    /**Delay between consecutive batches while the writer is catching up, pacing
how fast it uploads to the storage backend.*/
    #[serde(default = "defaults::cloud_archival_writer_config_catch_up_throttle")]
    pub catch_up_throttle: DurationAsStdSchemaProvider,
    ///Interval at which the system checks for new blocks or chunks to archive.
    #[serde(default = "defaults::cloud_archival_writer_config_polling_interval")]
    pub polling_interval: DurationAsStdSchemaProvider,
    /**Cadence of state snapshots, in epochs. Higher values reduce bucket cost at
the expense of potentially longer delta replay during reader bootstrap.*/
    #[serde(default = "defaults::default_u64::<u64, 10>")]
    pub snapshot_every_n_epochs: u64,
}
impl ::std::default::Default for CloudArchivalWriterConfig {
    fn default() -> Self {
        Self {
            archive_block_data: Default::default(),
            catch_up_throttle: defaults::cloud_archival_writer_config_catch_up_throttle(),
            polling_interval: defaults::cloud_archival_writer_config_polling_interval(),
            snapshot_every_n_epochs: defaults::default_u64::<u64, 10>(),
        }
    }
}
///`CompilationError`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CompilationError {
    CodeDoesNotExist { account_id: AccountId },
    PrepareError(PrepareError),
    /**This is for defense in depth.
We expect our runtime-independent preparation code to fully catch all invalid wasms,
but, if it ever misses something we’ll emit this error*/
    WasmerCompileError { msg: ::std::string::String },
}
impl ::std::convert::From<PrepareError> for CompilationError {
    fn from(value: PrepareError) -> Self {
        Self::PrepareError(value)
    }
}
///The configuration for congestion control. More info about congestion [here](https://near.github.io/nearcore/architecture/how/receipt-congestion.html?highlight=congestion#receipt-congestion)
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CongestionControlConfigView {
    /**How much gas the chosen allowed shard can send to a 100% congested shard.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub allowed_shard_outgoing_gas: ::std::option::Option<NearGas>,
    /**How much gas in delayed receipts of a shard is 100% incoming congestion.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_congestion_incoming_gas: ::std::option::Option<NearGas>,
    /**How much memory space of all delayed and buffered receipts in a shard is
considered 100% congested.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_congestion_memory_consumption: ::std::option::Option<u64>,
    ///How many missed chunks in a row in a shard is considered 100% congested.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_congestion_missed_chunks: ::std::option::Option<u64>,
    /**How much gas in outgoing buffered receipts of a shard is 100% congested.

Outgoing congestion contributes to overall congestion, which reduces how
much other shards are allowed to forward to this shard.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_congestion_outgoing_gas: ::std::option::Option<NearGas>,
    /**The maximum amount of gas attached to receipts a shard can forward to
another shard per chunk.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_outgoing_gas: ::std::option::Option<NearGas>,
    /**The maximum amount of gas in a chunk spent on converting new transactions to
receipts.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_tx_gas: ::std::option::Option<NearGas>,
    /**The minimum gas each shard can send to a shard that is not fully congested.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_outgoing_gas: ::std::option::Option<NearGas>,
    /**The smallest size a receipt counts for bandwidth and congestion.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default)]
    pub min_receipt_congestion_size: u64,
    /**The minimum amount of gas in a chunk spent on converting new transactions
to receipts, as long as the receiving shard is not congested.

See [`CongestionControlConfig`] for more details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_tx_gas: ::std::option::Option<NearGas>,
    /**How much congestion a shard can tolerate before it stops all shards from
accepting new transactions with the receiver set to the congested shard.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub reject_tx_congestion_threshold: ::std::option::Option<f64>,
}
impl ::std::default::Default for CongestionControlConfigView {
    fn default() -> Self {
        Self {
            allowed_shard_outgoing_gas: Default::default(),
            max_congestion_incoming_gas: Default::default(),
            max_congestion_memory_consumption: Default::default(),
            max_congestion_missed_chunks: Default::default(),
            max_congestion_outgoing_gas: Default::default(),
            max_outgoing_gas: Default::default(),
            max_tx_gas: Default::default(),
            min_outgoing_gas: Default::default(),
            min_receipt_congestion_size: Default::default(),
            min_tx_gas: Default::default(),
            reject_tx_congestion_threshold: Default::default(),
        }
    }
}
///Stores the congestion level of a shard. More info about congestion [here](https://near.github.io/nearcore/architecture/how/receipt-congestion.html?highlight=congestion#receipt-congestion)
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CongestionInfoView {
    pub allowed_shard: u16,
    pub buffered_receipts_gas: ::std::string::String,
    pub delayed_receipts_gas: ::std::string::String,
    pub receipt_bytes: u64,
}
///Shows gas profile. More info [here](https://near.github.io/nearcore/architecture/gas/gas_profile.html?highlight=WASM_HOST_COST#example-transaction-gas-profile).
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CostGasUsed {
    pub cost: ::std::string::String,
    ///Either ACTION_COST or WASM_HOST_COST.
    pub cost_category: ::std::string::String,
    pub gas_used: ::std::string::String,
}
///Create account action
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct CreateAccountAction(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for CreateAccountAction {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<CreateAccountAction>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: CreateAccountAction) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for CreateAccountAction {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`CryptoHash`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct CryptoHash(pub ::std::string::String);
impl ::std::ops::Deref for CryptoHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<CryptoHash> for ::std::string::String {
    fn from(value: CryptoHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for CryptoHash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for CryptoHash {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for CryptoHash {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///Describes information about the current epoch validator
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CurrentEpochValidatorInfo {
    pub account_id: AccountId,
    pub is_slashed: bool,
    pub num_expected_blocks: u64,
    #[serde(default)]
    pub num_expected_chunks: u64,
    /**Number of chunks this validator was expected to produce in each shard.
Each entry in the array corresponds to the shard in the `shards_produced` array.*/
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub num_expected_chunks_per_shard: ::std::vec::Vec<u64>,
    #[serde(default)]
    pub num_expected_endorsements: u64,
    /**Number of chunks this validator was expected to validate and endorse in each shard.
Each entry in the array corresponds to the shard in the `shards_endorsed` array.*/
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub num_expected_endorsements_per_shard: ::std::vec::Vec<u64>,
    pub num_produced_blocks: u64,
    #[serde(default)]
    pub num_produced_chunks: u64,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub num_produced_chunks_per_shard: ::std::vec::Vec<u64>,
    #[serde(default)]
    pub num_produced_endorsements: u64,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub num_produced_endorsements_per_shard: ::std::vec::Vec<u64>,
    pub public_key: PublicKey,
    ///Shards this validator is assigned to as chunk producer in the current epoch.
    pub shards: ::std::vec::Vec<ShardId>,
    ///Shards this validator is assigned to as chunk validator in the current epoch.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub shards_endorsed: ::std::vec::Vec<ShardId>,
    pub stake: NearToken,
}
///The fees settings for a data receipt creation
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DataReceiptCreationConfigView {
    /**Base cost of creating a data receipt.
Both `send` and `exec` costs are burned when a new receipt has input dependencies. The gas
is charged for each input dependency. The dependencies are specified when a receipt is
created using `promise_then` and `promise_batch_then`.
NOTE: Any receipt with output dependencies will produce data receipts. Even if it fails.
Even if the last action is not a function call (in case of success it will return empty
value).*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base_cost: ::std::option::Option<Fee>,
    /**Additional cost per byte sent.
Both `send` and `exec` costs are burned when a function call finishes execution and returns
`N` bytes of data to every output dependency. For each output dependency the cost is
`(send(sir) + exec()) * N`.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub cost_per_byte: ::std::option::Option<Fee>,
}
impl ::std::default::Default for DataReceiptCreationConfigView {
    fn default() -> Self {
        Self {
            base_cost: Default::default(),
            cost_per_byte: Default::default(),
        }
    }
}
///`DataReceiverView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DataReceiverView {
    pub data_id: CryptoHash,
    pub receiver_id: AccountId,
}
///This action allows to execute the inner actions behalf of the defined sender.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DelegateAction {
    /**List of actions to be executed.

With the meta transactions MVP defined in NEP-366, nested
DelegateActions are not allowed. A separate type is used to enforce it.*/
    pub actions: ::std::vec::Vec<NonDelegateAction>,
    ///The maximal height of the block in the blockchain below which the given DelegateAction is valid.
    pub max_block_height: u64,
    /**Nonce to ensure that the same delegate action is not sent twice by a
relayer and should match for given account's `public_key`.
After this action is processed it will increment.*/
    pub nonce: u64,
    ///Public key used to sign this delegated action.
    pub public_key: PublicKey,
    ///Receiver of the delegated actions.
    pub receiver_id: AccountId,
    ///Signer of the delegated actions
    pub sender_id: AccountId,
}
/**Delegate action with gas key support: `nonce` selects either the access
key's nonce or one of a gas key's parallel nonces by index, mirroring
`TransactionV1`.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DelegateActionV2 {
    ///List of actions to be executed.
    pub actions: ::std::vec::Vec<NonDelegateAction>,
    ///The maximal height of the block in the blockchain below which the given DelegateActionV2 is valid.
    pub max_block_height: u64,
    /**Nonce of the signing key, advanced when this action is processed. For
a gas key it also selects which of the parallel nonces to advance.*/
    pub nonce: TransactionNonce,
    ///Public key used to sign this delegated action.
    pub public_key: PublicKey,
    ///Receiver of the delegated actions.
    pub receiver_id: AccountId,
    ///Signer of the delegated actions
    pub sender_id: AccountId,
}
///`DeleteAccountAction`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeleteAccountAction {
    pub beneficiary_id: AccountId,
}
///`DeleteKeyAction`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeleteKeyAction {
    ///A public key associated with the access_key to be deleted.
    pub public_key: PublicKey,
}
///Deploy contract action
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeployContractAction {
    ///WebAssembly binary
    pub code: ::std::string::String,
}
///Deploy global contract action
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeployGlobalContractAction {
    ///WebAssembly binary
    pub code: ::std::string::String,
    pub deploy_mode: GlobalContractDeployMode,
}
/**Reason why a gas key transaction failed at the deposit/account level.
In these cases, gas is still charged from the gas key.*/
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum DepositCostFailureReason {
    NotEnoughBalance,
    LackBalanceForState,
}
impl ::std::fmt::Display for DepositCostFailureReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::NotEnoughBalance => f.write_str("NotEnoughBalance"),
            Self::LackBalanceForState => f.write_str("LackBalanceForState"),
        }
    }
}
impl ::std::str::FromStr for DepositCostFailureReason {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "NotEnoughBalance" => Ok(Self::NotEnoughBalance),
            "LackBalanceForState" => Ok(Self::LackBalanceForState),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for DepositCostFailureReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for DepositCostFailureReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DepositCostFailureReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`DetailedDebugStatus`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DetailedDebugStatus {
    pub block_production_delay_millis: u64,
    pub catchup_status: ::std::vec::Vec<CatchupStatusView>,
    pub current_head_status: BlockStatusView,
    pub current_header_head_status: BlockStatusView,
    pub network_info: NetworkInfoView,
    pub sync_status: ::std::string::String,
}
///`DeterministicAccountStateInit`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum DeterministicAccountStateInit {
    V1(DeterministicAccountStateInitV1),
}
impl ::std::convert::From<DeterministicAccountStateInitV1>
for DeterministicAccountStateInit {
    fn from(value: DeterministicAccountStateInitV1) -> Self {
        Self::V1(value)
    }
}
///`DeterministicAccountStateInitV1`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeterministicAccountStateInitV1 {
    pub code: GlobalContractIdentifier,
    pub data: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
}
///`DeterministicStateInitAction`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DeterministicStateInitAction {
    pub deposit: NearToken,
    pub state_init: DeterministicAccountStateInit,
}
///`Direction`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum Direction {
    Left,
    Right,
}
impl ::std::fmt::Display for Direction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Left => f.write_str("Left"),
            Self::Right => f.write_str("Right"),
        }
    }
}
impl ::std::str::FromStr for Direction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Left" => Ok(Self::Left),
            "Right" => Ok(Self::Right),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Direction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for Direction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Direction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Configures how to dump state to external storage.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DumpConfig {
    ///Location of a json file with credentials allowing access to the bucket.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub credentials_file: ::std::option::Option<::std::string::String>,
    /**How often to check if a new epoch has started.
Feel free to set to `None`, defaults are sensible.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub iteration_delay: ::std::option::Option<DurationAsStdSchemaProvider>,
    ///Specifies where to write the obtained state parts.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub location: ::std::option::Option<ExternalStorageLocation>,
    /**Use in case a node that dumps state to the external storage
gets in trouble.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_dump_for_shards: ::std::option::Option<::std::vec::Vec<ShardId>>,
}
impl ::std::default::Default for DumpConfig {
    fn default() -> Self {
        Self {
            credentials_file: Default::default(),
            iteration_delay: Default::default(),
            location: Default::default(),
            restart_dump_for_shards: Default::default(),
        }
    }
}
///`DurationAsStdSchemaProvider`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DurationAsStdSchemaProvider {
    pub nanos: i32,
    pub secs: i64,
}
///`EccTransaction`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct EccTransaction(pub ::std::string::String);
impl ::std::ops::Deref for EccTransaction {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<EccTransaction> for ::std::string::String {
    fn from(value: EccTransaction) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for EccTransaction {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for EccTransaction {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for EccTransaction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`EccTransactionView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EccTransactionView {
    pub contract_id: AccountId,
    pub payload: ::std::string::String,
    ///The universal account state init this copy of the call carries.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_init: ::std::option::Option<::std::string::String>,
    ///The unique id of this copy of the call, its outcome id.
    pub transaction_id: CryptoHash,
}
/**Epoch identifier -- wrapped hash, to make it easier to distinguish.
EpochId of epoch T is the hash of last block in T-2
EpochId of first two epochs is 0*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct EpochId(pub CryptoHash);
impl ::std::ops::Deref for EpochId {
    type Target = CryptoHash;
    fn deref(&self) -> &CryptoHash {
        &self.0
    }
}
impl ::std::convert::From<EpochId> for CryptoHash {
    fn from(value: EpochId) -> Self {
        value.0
    }
}
impl ::std::convert::From<CryptoHash> for EpochId {
    fn from(value: CryptoHash) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for EpochId {
    type Err = <CryptoHash as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
impl ::std::convert::TryFrom<&str> for EpochId {
    type Error = <CryptoHash as ::std::str::FromStr>::Err;
    fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<String> for EpochId {
    type Error = <CryptoHash as ::std::str::FromStr>::Err;
    fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::fmt::Display for EpochId {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`EpochSyncConfig`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EpochSyncConfig {
    /**Number of epochs behind the network head beyond which the node will use
epoch sync instead of header sync. At the consumption site, this is
multiplied by epoch_length to get the horizon in blocks.*/
    #[serde(default = "defaults::default_u64::<u64, 2>")]
    pub epoch_sync_horizon_num_epochs: u64,
    /**Timeout for epoch sync requests. The node will continue retrying indefinitely even
if this timeout is exceeded.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout_for_epoch_sync: ::std::option::Option<DurationAsStdSchemaProvider>,
}
impl ::std::default::Default for EpochSyncConfig {
    fn default() -> Self {
        Self {
            epoch_sync_horizon_num_epochs: defaults::default_u64::<u64, 2>(),
            timeout_for_epoch_sync: Default::default(),
        }
    }
}
///`ExecutionMetadataView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExecutionMetadataView {
    /**One entry per action in the receipt (V4+ only): the contract attached
to the receiver account immediately before that action ran. The inner
`Option` is `Some` (a tagged contract object) when the account had a
contract and `None` (rendered as JSON `null`) when it did not (e.g. an
account with no code, or one that did not yet exist). The outer
`Option` is `None` for older metadata versions.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub contracts: ::std::option::Option<
        ::std::vec::Vec<::std::option::Option<AccountContractView>>,
    >,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub gas_profile: ::std::option::Option<::std::vec::Vec<CostGasUsed>>,
    pub version: u32,
}
///`ExecutionOutcomeView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExecutionOutcomeView {
    /**The id of the account on which the execution happens. For transaction this is signer_id,
for receipt this is receiver_id.*/
    pub executor_id: AccountId,
    ///The amount of the gas burnt by the given transaction or receipt.
    pub gas_burnt: NearGas,
    ///Logs from this transaction or receipt.
    pub logs: ::std::vec::Vec<::std::string::String>,
    ///Execution metadata, versioned
    #[serde(default = "defaults::execution_outcome_view_metadata")]
    pub metadata: ExecutionMetadataView,
    ///Receipt IDs generated by this transaction or receipt.
    pub receipt_ids: ::std::vec::Vec<CryptoHash>,
    ///Execution status. Contains the result in case of successful execution.
    pub status: ExecutionStatusView,
    /**The amount of tokens burnt corresponding to the burnt gas amount.
This value doesn't always equal to the `gas_burnt` multiplied by the gas price, because
the prepaid gas price might be lower than the actual gas price and it creates a deficit.
`tokens_burnt` also contains the penalty subtracted from refunds, while
`gas_burnt` only contains the gas that we actually burn for the execution.*/
    pub tokens_burnt: NearToken,
}
///`ExecutionOutcomeWithIdView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExecutionOutcomeWithIdView {
    pub block_hash: CryptoHash,
    pub id: CryptoHash,
    pub outcome: ExecutionOutcomeView,
    pub proof: ::std::vec::Vec<MerklePathItem>,
}
///`ExecutionStatusView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ExecutionStatusView {
    ///The execution is pending or unknown.
    Unknown,
    ///The execution has failed.
    Failure(TxExecutionError),
    ///The final action succeeded and returned some value or an empty vec encoded in base64.
    SuccessValue(::std::string::String),
    /**The final action of the receipt returned a promise or the signed transaction was converted
to a receipt. Contains the receipt_id of the generated receipt.*/
    SuccessReceiptId(CryptoHash),
}
impl ::std::convert::From<TxExecutionError> for ExecutionStatusView {
    fn from(value: TxExecutionError) -> Self {
        Self::Failure(value)
    }
}
impl ::std::convert::From<CryptoHash> for ExecutionStatusView {
    fn from(value: CryptoHash) -> Self {
        Self::SuccessReceiptId(value)
    }
}
/**Typed view of ExtCostsConfig to preserve JSON output field names in protocol
config RPC output.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExtCostsConfigView {
    ///Base cost for multiexp
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub alt_bn128_g1_multiexp_base: ::std::option::Option<NearGas>,
    ///Per element cost for multiexp
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub alt_bn128_g1_multiexp_element: ::std::option::Option<NearGas>,
    ///Base cost for sum
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub alt_bn128_g1_sum_base: ::std::option::Option<NearGas>,
    ///Per element cost for sum
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub alt_bn128_g1_sum_element: ::std::option::Option<NearGas>,
    ///Base cost for pairing check
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub alt_bn128_pairing_check_base: ::std::option::Option<NearGas>,
    ///Per element cost for pairing check
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub alt_bn128_pairing_check_element: ::std::option::Option<NearGas>,
    ///Base cost for calling a host function.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_g1_multiexp_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_g1_multiexp_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_g2_multiexp_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_g2_multiexp_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_map_fp2_to_g2_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_map_fp2_to_g2_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_map_fp_to_g1_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_map_fp_to_g1_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p1_decompress_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p1_decompress_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p1_sum_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p1_sum_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p2_decompress_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p2_decompress_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p2_sum_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_p2_sum_element: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_pairing_base: ::std::option::Option<NearGas>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_pairing_element: ::std::option::Option<NearGas>,
    ///Base cost of loading a pre-compiled contract
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub contract_loading_base: ::std::option::Option<NearGas>,
    ///Cost per byte of loading a pre-compiled contract
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub contract_loading_bytes: ::std::option::Option<NearGas>,
    ///Cost of calling ecrecover
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ecrecover_base: ::std::option::Option<NearGas>,
    ///Cost of getting ed25519 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ed25519_verify_base: ::std::option::Option<NearGas>,
    ///Cost of getting ed25519 per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ed25519_verify_byte: ::std::option::Option<NearGas>,
    ///Cost of getting sha256 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub keccak256_base: ::std::option::Option<NearGas>,
    ///Cost of getting sha256 per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub keccak256_byte: ::std::option::Option<NearGas>,
    ///Cost of getting sha256 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub keccak512_base: ::std::option::Option<NearGas>,
    ///Cost of getting sha256 per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub keccak512_byte: ::std::option::Option<NearGas>,
    ///Cost for calling logging.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub log_base: ::std::option::Option<NearGas>,
    ///Cost for logging per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub log_byte: ::std::option::Option<NearGas>,
    ///Cost of ML-DSA-65 signature verification base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ml_dsa_verify_base: ::std::option::Option<NearGas>,
    ///Cost of ML-DSA-65 signature verification per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ml_dsa_verify_byte: ::std::option::Option<NearGas>,
    ///Cost of P-256 ECDSA signature verification base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub p256_verify_base: ::std::option::Option<NearGas>,
    ///Cost of P-256 ECDSA signature verification per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub p256_verify_byte: ::std::option::Option<NearGas>,
    ///Cost for calling `promise_and`
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub promise_and_base: ::std::option::Option<NearGas>,
    ///Cost for calling `promise_and` for each promise
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub promise_and_per_promise: ::std::option::Option<NearGas>,
    ///Cost for calling `promise_return`
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub promise_return: ::std::option::Option<NearGas>,
    ///Cost for reading trie node from memory
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub read_cached_trie_node: ::std::option::Option<NearGas>,
    ///Base cost for guest memory read
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub read_memory_base: ::std::option::Option<NearGas>,
    ///Cost for guest memory read
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub read_memory_byte: ::std::option::Option<NearGas>,
    ///Base cost for reading from register
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub read_register_base: ::std::option::Option<NearGas>,
    ///Cost for reading byte from register
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub read_register_byte: ::std::option::Option<NearGas>,
    ///Cost of getting ripemd160 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ripemd160_base: ::std::option::Option<NearGas>,
    ///Cost of getting ripemd160 per message block
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ripemd160_block: ::std::option::Option<NearGas>,
    ///Cost of getting sha256 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha256_base: ::std::option::Option<NearGas>,
    ///Cost of getting sha256 per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha256_byte: ::std::option::Option<NearGas>,
    ///Cost of getting sha3-256 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha3_256_base: ::std::option::Option<NearGas>,
    ///Cost of getting sha3-256 per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha3_256_byte: ::std::option::Option<NearGas>,
    ///Cost of getting sha3-384 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha3_384_base: ::std::option::Option<NearGas>,
    ///Cost of getting sha3-384 per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha3_384_byte: ::std::option::Option<NearGas>,
    ///Cost of getting sha3-512 base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha3_512_base: ::std::option::Option<NearGas>,
    ///Cost of getting sha3-512 per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha3_512_byte: ::std::option::Option<NearGas>,
    ///Storage trie check for key existence cost base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_has_key_base: ::std::option::Option<NearGas>,
    ///Storage trie check for key existence per key byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_has_key_byte: ::std::option::Option<NearGas>,
    ///Create trie range iterator cost per byte of from key.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_create_from_byte: ::std::option::Option<NearGas>,
    ///Create trie prefix iterator cost base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_create_prefix_base: ::std::option::Option<NearGas>,
    ///Create trie prefix iterator cost per byte.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_create_prefix_byte: ::std::option::Option<NearGas>,
    ///Create trie range iterator cost base
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_create_range_base: ::std::option::Option<NearGas>,
    ///Create trie range iterator cost per byte of to key.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_create_to_byte: ::std::option::Option<NearGas>,
    ///Trie iterator per key base cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_next_base: ::std::option::Option<NearGas>,
    ///Trie iterator next key byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_next_key_byte: ::std::option::Option<NearGas>,
    ///Trie iterator next key byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_iter_next_value_byte: ::std::option::Option<NearGas>,
    ///Storage trie read key overhead base cost, when doing large reads
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_large_read_overhead_base: ::std::option::Option<NearGas>,
    ///Storage trie read key overhead  per-byte cost, when doing large reads
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_large_read_overhead_byte: ::std::option::Option<NearGas>,
    ///Storage trie read key base cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_read_base: ::std::option::Option<NearGas>,
    ///Storage trie read key per byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_read_key_byte: ::std::option::Option<NearGas>,
    ///Storage trie read value cost per byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_read_value_byte: ::std::option::Option<NearGas>,
    ///Remove key from trie base cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_remove_base: ::std::option::Option<NearGas>,
    ///Remove key from trie per byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_remove_key_byte: ::std::option::Option<NearGas>,
    ///Remove key from trie ret value byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_remove_ret_value_byte: ::std::option::Option<NearGas>,
    ///Storage trie write key base cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_write_base: ::std::option::Option<NearGas>,
    ///Storage trie write cost per byte of evicted value.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_write_evicted_byte: ::std::option::Option<NearGas>,
    ///Storage trie write key per byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_write_key_byte: ::std::option::Option<NearGas>,
    ///Storage trie write value per byte cost
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_write_value_byte: ::std::option::Option<NearGas>,
    ///Cost per reading trie node from DB
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub touching_trie_node: ::std::option::Option<NearGas>,
    ///Base cost of deriving a `0u` account id from a raw state init.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub universal_state_init_to_account_id_base: ::std::option::Option<NearGas>,
    ///Per byte of the raw state init.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub universal_state_init_to_account_id_byte: ::std::option::Option<NearGas>,
    ///Base cost of decoding utf16. It's used for `log_utf16`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub utf16_decoding_base: ::std::option::Option<NearGas>,
    ///Cost per byte of decoding utf16. It's used for `log_utf16`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub utf16_decoding_byte: ::std::option::Option<NearGas>,
    ///Base cost of decoding utf8. It's used for `log_utf8` and `panic_utf8`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub utf8_decoding_base: ::std::option::Option<NearGas>,
    ///Cost per byte of decoding utf8. It's used for `log_utf8` and `panic_utf8`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub utf8_decoding_byte: ::std::option::Option<NearGas>,
    ///Cost of calling `validator_stake`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub validator_stake_base: ::std::option::Option<NearGas>,
    ///Cost of calling `validator_total_stake`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub validator_total_stake_base: ::std::option::Option<NearGas>,
    ///Base cost for guest memory write
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub write_memory_base: ::std::option::Option<NearGas>,
    ///Cost for guest memory write per byte
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub write_memory_byte: ::std::option::Option<NearGas>,
    ///Base cost for writing into register
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub write_register_base: ::std::option::Option<NearGas>,
    ///Cost for writing byte into register
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub write_register_byte: ::std::option::Option<NearGas>,
    ///Base cost for creating a yield promise.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub yield_create_base: ::std::option::Option<NearGas>,
    ///Per byte cost of arguments and method name.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub yield_create_byte: ::std::option::Option<NearGas>,
    /**Base cost for creating a yield promise with a user-provided yield ID
(covers the additional trie writes for the yield_id<->data_id mapping).*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub yield_create_with_id_base: ::std::option::Option<NearGas>,
    ///Base cost for resuming a yield receipt.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub yield_resume_base: ::std::option::Option<NearGas>,
    ///Per byte cost of resume payload.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub yield_resume_byte: ::std::option::Option<NearGas>,
}
impl ::std::default::Default for ExtCostsConfigView {
    fn default() -> Self {
        Self {
            alt_bn128_g1_multiexp_base: Default::default(),
            alt_bn128_g1_multiexp_element: Default::default(),
            alt_bn128_g1_sum_base: Default::default(),
            alt_bn128_g1_sum_element: Default::default(),
            alt_bn128_pairing_check_base: Default::default(),
            alt_bn128_pairing_check_element: Default::default(),
            base: Default::default(),
            bls12381_g1_multiexp_base: Default::default(),
            bls12381_g1_multiexp_element: Default::default(),
            bls12381_g2_multiexp_base: Default::default(),
            bls12381_g2_multiexp_element: Default::default(),
            bls12381_map_fp2_to_g2_base: Default::default(),
            bls12381_map_fp2_to_g2_element: Default::default(),
            bls12381_map_fp_to_g1_base: Default::default(),
            bls12381_map_fp_to_g1_element: Default::default(),
            bls12381_p1_decompress_base: Default::default(),
            bls12381_p1_decompress_element: Default::default(),
            bls12381_p1_sum_base: Default::default(),
            bls12381_p1_sum_element: Default::default(),
            bls12381_p2_decompress_base: Default::default(),
            bls12381_p2_decompress_element: Default::default(),
            bls12381_p2_sum_base: Default::default(),
            bls12381_p2_sum_element: Default::default(),
            bls12381_pairing_base: Default::default(),
            bls12381_pairing_element: Default::default(),
            contract_loading_base: Default::default(),
            contract_loading_bytes: Default::default(),
            ecrecover_base: Default::default(),
            ed25519_verify_base: Default::default(),
            ed25519_verify_byte: Default::default(),
            keccak256_base: Default::default(),
            keccak256_byte: Default::default(),
            keccak512_base: Default::default(),
            keccak512_byte: Default::default(),
            log_base: Default::default(),
            log_byte: Default::default(),
            ml_dsa_verify_base: Default::default(),
            ml_dsa_verify_byte: Default::default(),
            p256_verify_base: Default::default(),
            p256_verify_byte: Default::default(),
            promise_and_base: Default::default(),
            promise_and_per_promise: Default::default(),
            promise_return: Default::default(),
            read_cached_trie_node: Default::default(),
            read_memory_base: Default::default(),
            read_memory_byte: Default::default(),
            read_register_base: Default::default(),
            read_register_byte: Default::default(),
            ripemd160_base: Default::default(),
            ripemd160_block: Default::default(),
            sha256_base: Default::default(),
            sha256_byte: Default::default(),
            sha3_256_base: Default::default(),
            sha3_256_byte: Default::default(),
            sha3_384_base: Default::default(),
            sha3_384_byte: Default::default(),
            sha3_512_base: Default::default(),
            sha3_512_byte: Default::default(),
            storage_has_key_base: Default::default(),
            storage_has_key_byte: Default::default(),
            storage_iter_create_from_byte: Default::default(),
            storage_iter_create_prefix_base: Default::default(),
            storage_iter_create_prefix_byte: Default::default(),
            storage_iter_create_range_base: Default::default(),
            storage_iter_create_to_byte: Default::default(),
            storage_iter_next_base: Default::default(),
            storage_iter_next_key_byte: Default::default(),
            storage_iter_next_value_byte: Default::default(),
            storage_large_read_overhead_base: Default::default(),
            storage_large_read_overhead_byte: Default::default(),
            storage_read_base: Default::default(),
            storage_read_key_byte: Default::default(),
            storage_read_value_byte: Default::default(),
            storage_remove_base: Default::default(),
            storage_remove_key_byte: Default::default(),
            storage_remove_ret_value_byte: Default::default(),
            storage_write_base: Default::default(),
            storage_write_evicted_byte: Default::default(),
            storage_write_key_byte: Default::default(),
            storage_write_value_byte: Default::default(),
            touching_trie_node: Default::default(),
            universal_state_init_to_account_id_base: Default::default(),
            universal_state_init_to_account_id_byte: Default::default(),
            utf16_decoding_base: Default::default(),
            utf16_decoding_byte: Default::default(),
            utf8_decoding_base: Default::default(),
            utf8_decoding_byte: Default::default(),
            validator_stake_base: Default::default(),
            validator_total_stake_base: Default::default(),
            write_memory_base: Default::default(),
            write_memory_byte: Default::default(),
            write_register_base: Default::default(),
            write_register_byte: Default::default(),
            yield_create_base: Default::default(),
            yield_create_byte: Default::default(),
            yield_create_with_id_base: Default::default(),
            yield_resume_base: Default::default(),
            yield_resume_byte: Default::default(),
        }
    }
}
/**A share of a chunk's limits that its external calls used up, with what the chunk's earlier
external calls used and the share.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ExternalCallChunkLimit {
    /**The compute used by the chunk's earlier external calls reached their share of the chunk's
compute limit.*/
    Compute { limit: u64, used: u64 },
    /**The storage proof recorded by the chunk's earlier external calls reached their share of
the chunk's storage proof limit.*/
    StorageProof { limit: u64, used: u64 },
}
///Limits on external contract calls, per call and per chunk.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ExternalCallsConfigView {
    ///The share of the chunk's compute limit that its external calls may use.
    pub chunk_compute_share: [i32; 2usize],
    /**The share of `main_storage_proof_size_soft_limit` that a chunk's external calls may
record.*/
    pub chunk_storage_proof_share: [i32; 2usize],
    ///The share of `combined_transactions_size_limit` that a chunk's external calls may take.
    pub chunk_transactions_size_share: [i32; 2usize],
    ///Max storage proof an external call's run may record, in bytes.
    pub max_call_recorded_size: u32,
    ///Max size of an external contract call, in bytes.
    pub max_call_size: u64,
    ///Max number of external calls in a chunk.
    pub max_calls_per_chunk: u64,
}
///Supported external storage backends and their minimal config.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ExternalStorageLocation {
    S3 {
        ///Location on S3.
        bucket: ::std::string::String,
        ///Data may only be available in certain locations.
        region: ::std::string::String,
    },
    ///Local filesystem root for storing data.
    Filesystem { root_dir: ::std::string::String },
    ///Google Cloud Storage bucket name.
    #[serde(rename = "GCS")]
    Gcs { bucket: ::std::string::String },
}
/**Costs associated with an object that can only be sent over the network (and executed
by the receiver).
NOTE: `send_sir` or `send_not_sir` fees are usually burned when the item is being created.
And `execution` fee is burned when the item is being executed.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Fee {
    ///Fee for executing the object.
    pub execution: NearGas,
    ///Fee for sending an object potentially across the shards.
    pub send_not_sir: NearGas,
    /**Fee for sending an object from the sender to itself, guaranteeing that it does not leave
the shard.*/
    pub send_sir: NearGas,
}
/**Execution outcome of the transaction and all the subsequent receipts.
Could be not finalized yet*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FinalExecutionOutcomeView {
    ///The execution outcome of receipts.
    pub receipts_outcome: ::std::vec::Vec<ExecutionOutcomeWithIdView>,
    /**Execution status defined by chain.rs:get_final_transaction_result
FinalExecutionStatus::NotStarted - the tx is not converted to the receipt yet
FinalExecutionStatus::Started - we have at least 1 receipt, but the first leaf receipt_id (using dfs) hasn't finished the execution
FinalExecutionStatus::Failure - the result of the first leaf receipt_id
FinalExecutionStatus::SuccessValue - the result of the first leaf receipt_id*/
    pub status: FinalExecutionStatus,
    ///The transaction, signed or an external call.
    pub transaction: TransactionEnvelopeView,
    ///The execution outcome of the transaction.
    pub transaction_outcome: ExecutionOutcomeWithIdView,
}
/**Final execution outcome of the transaction and all of subsequent the receipts. Also includes
the generated receipt.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FinalExecutionOutcomeWithReceiptView {
    ///Receipts generated from the transaction
    pub receipts: ::std::vec::Vec<ReceiptView>,
    ///The execution outcome of receipts.
    pub receipts_outcome: ::std::vec::Vec<ExecutionOutcomeWithIdView>,
    /**Execution status defined by chain.rs:get_final_transaction_result
FinalExecutionStatus::NotStarted - the tx is not converted to the receipt yet
FinalExecutionStatus::Started - we have at least 1 receipt, but the first leaf receipt_id (using dfs) hasn't finished the execution
FinalExecutionStatus::Failure - the result of the first leaf receipt_id
FinalExecutionStatus::SuccessValue - the result of the first leaf receipt_id*/
    pub status: FinalExecutionStatus,
    ///The transaction, signed or an external call.
    pub transaction: TransactionEnvelopeView,
    ///The execution outcome of the transaction.
    pub transaction_outcome: ExecutionOutcomeWithIdView,
}
///`FinalExecutionStatus`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum FinalExecutionStatus {
    ///The execution has not yet started.
    NotStarted,
    ///The execution has started and still going.
    Started,
    ///The execution has failed with the given error.
    Failure(TxExecutionError),
    ///The execution has succeeded and returned some value or an empty vec encoded in base64.
    SuccessValue(::std::string::String),
}
impl ::std::convert::From<TxExecutionError> for FinalExecutionStatus {
    fn from(value: TxExecutionError) -> Self {
        Self::Failure(value)
    }
}
///Different types of finality.
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum Finality {
    #[serde(rename = "optimistic")]
    Optimistic,
    #[serde(rename = "near-final")]
    NearFinal,
    #[serde(rename = "final")]
    Final,
}
impl ::std::fmt::Display for Finality {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Optimistic => f.write_str("optimistic"),
            Self::NearFinal => f.write_str("near-final"),
            Self::Final => f.write_str("final"),
        }
    }
}
impl ::std::str::FromStr for Finality {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "optimistic" => Ok(Self::Optimistic),
            "near-final" => Ok(Self::NearFinal),
            "final" => Ok(Self::Final),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for Finality {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for Finality {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Finality {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**This type is used to mark function arguments.

NOTE: The main reason for this to exist (except the type-safety) is that the value is
transparently serialized and deserialized as a base64-encoded string when serde is used
(serde_json).*/
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct FunctionArgs(pub ::std::string::String);
impl ::std::ops::Deref for FunctionArgs {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<FunctionArgs> for ::std::string::String {
    fn from(value: FunctionArgs) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for FunctionArgs {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for FunctionArgs {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for FunctionArgs {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`FunctionCallAction`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FunctionCallAction {
    pub args: ::std::string::String,
    pub deposit: NearToken,
    pub gas: NearGas,
    pub method_name: ::std::string::String,
}
/**Serializable version of `near-vm-runner::FunctionCallError`.

Must never reorder/remove elements, can only add new variants at the end (but do that very
carefully). It describes stable serialization format, and only used by serialization logic.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum FunctionCallError {
    WasmUnknownError,
    #[serde(rename = "_EVMError")]
    EvmError,
    ///Wasm compilation error
    CompilationError(CompilationError),
    /**Wasm binary env link error

Note: this is only to deserialize old data, use execution error for new data*/
    LinkError { msg: ::std::string::String },
    ///Import/export resolve error
    MethodResolveError(MethodResolveError),
    /**A trap happened during execution of a binary

Note: this is only to deserialize old data, use execution error for new data*/
    WasmTrap(WasmTrap),
    ///Note: this is only to deserialize old data, use execution error for new data
    HostError(HostError),
    ExecutionError(::std::string::String),
}
impl ::std::convert::From<CompilationError> for FunctionCallError {
    fn from(value: CompilationError) -> Self {
        Self::CompilationError(value)
    }
}
impl ::std::convert::From<MethodResolveError> for FunctionCallError {
    fn from(value: MethodResolveError) -> Self {
        Self::MethodResolveError(value)
    }
}
impl ::std::convert::From<WasmTrap> for FunctionCallError {
    fn from(value: WasmTrap) -> Self {
        Self::WasmTrap(value)
    }
}
impl ::std::convert::From<HostError> for FunctionCallError {
    fn from(value: HostError) -> Self {
        Self::HostError(value)
    }
}
/**Grants limited permission to make transactions with FunctionCallActions
The permission can limit the allowed balance to be spent on the prepaid gas.
It also restrict the account ID of the receiver for this function call.
It also can restrict the method name for the allowed function calls.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FunctionCallPermission {
    /**Allowance is a balance limit to use by this access key to pay for function call gas and
transaction fees. When this access key is used, both account balance and the allowance is
decreased by the same value.
`None` means unlimited allowance.
NOTE: To change or increase the allowance, the old access key needs to be deleted and a new
access key should be created.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub allowance: ::std::option::Option<NearToken>,
    /**A list of method names that can be used. The access key only allows transactions with the
function call of one of the given method names.
Empty list means any method name can be used.*/
    pub method_names: ::std::vec::Vec<::std::string::String>,
    ///The access key only allows transactions with the given receiver's account id.
    pub receiver_id: ::std::string::String,
}
///`GasKeyInfo`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GasKeyInfo {
    pub balance: NearToken,
    pub num_nonces: u16,
}
///Configuration for garbage collection.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GcConfig {
    /**Maximum number of blocks to garbage collect at every garbage collection
call.*/
    #[serde(default = "defaults::default_u64::<u64, 2>")]
    pub gc_blocks_limit: u64,
    /**Maximum number of height to go through at each garbage collection step
when cleaning forks during garbage collection.*/
    #[serde(default = "defaults::default_u64::<u64, 100>")]
    pub gc_fork_clean_step: u64,
    ///Number of epochs for which we keep store data.
    #[serde(default = "defaults::default_u64::<u64, 5>")]
    pub gc_num_epochs_to_keep: u64,
    ///How often gc should be run
    #[serde(default = "defaults::gc_config_gc_step_period")]
    pub gc_step_period: DurationAsStdSchemaProvider,
}
impl ::std::default::Default for GcConfig {
    fn default() -> Self {
        Self {
            gc_blocks_limit: defaults::default_u64::<u64, 2>(),
            gc_fork_clean_step: defaults::default_u64::<u64, 100>(),
            gc_num_epochs_to_keep: defaults::default_u64::<u64, 5>(),
            gc_step_period: defaults::gc_config_gc_step_period(),
        }
    }
}
///`GenesisConfig`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GenesisConfig {
    ///Threshold for kicking out block producers, between 0 and 100.
    pub block_producer_kickout_threshold: u8,
    /**ID of the blockchain. This must be unique for every blockchain.
If your testnet blockchains do not have unique chain IDs, you will have a bad time.*/
    pub chain_id: ::std::string::String,
    /**Limits the number of shard changes in chunk producer assignments,
if algorithm is able to choose assignment with better balance of
number of chunk producers for shards.*/
    #[serde(default = "defaults::default_u64::<u64, 5>")]
    pub chunk_producer_assignment_changes_limit: u64,
    ///Threshold for kicking out chunk producers, between 0 and 100.
    pub chunk_producer_kickout_threshold: u8,
    ///Threshold for kicking out nodes which are only chunk validators, between 0 and 100.
    #[serde(default = "defaults::default_u64::<u8, 80>")]
    pub chunk_validator_only_kickout_threshold: u8,
    ///Enable dynamic re-sharding.
    pub dynamic_resharding: bool,
    ///Epoch length counted in block heights.
    pub epoch_length: u64,
    ///Fishermen stake threshold.
    pub fishermen_threshold: NearToken,
    ///Initial gas limit.
    pub gas_limit: NearGas,
    ///Gas price adjustment rate
    pub gas_price_adjustment_rate: [i32; 2usize],
    ///Height of genesis block.
    pub genesis_height: u64,
    ///Official time of blockchain start.
    pub genesis_time: ::chrono::DateTime<::chrono::offset::Utc>,
    pub max_gas_price: NearToken,
    ///Maximum inflation on the total supply every epoch.
    pub max_inflation_rate: [i32; 2usize],
    ///Max stake percentage of the validators we will kick out.
    #[serde(default = "defaults::default_u64::<u8, 100>")]
    pub max_kickout_stake_perc: u8,
    ///Minimum gas price. It is also the initial gas price.
    pub min_gas_price: NearToken,
    ///The minimum stake required for staking is last seat price divided by this number.
    #[serde(default = "defaults::default_u64::<u64, 10>")]
    pub minimum_stake_divisor: u64,
    /**The lowest ratio s/s_total any block producer can have.
See <https://github.com/near/NEPs/pull/167> for details*/
    #[serde(default = "defaults::genesis_config_minimum_stake_ratio")]
    pub minimum_stake_ratio: [i32; 2usize],
    ///The minimum number of validators each shard must have
    #[serde(default = "defaults::default_u64::<u64, 1>")]
    pub minimum_validators_per_shard: u64,
    ///Number of block producer seats at genesis.
    pub num_block_producer_seats: u64,
    ///Expected number of blocks per year
    pub num_blocks_per_year: u64,
    /**Number of chunk producers.
Don't mess it up with chunk-only producers feature which is deprecated.*/
    #[serde(default = "defaults::default_u64::<u64, 100>")]
    pub num_chunk_producer_seats: u64,
    #[serde(default = "defaults::default_u64::<u64, 300>")]
    pub num_chunk_validator_seats: u64,
    ///Online maximum threshold above which validator gets full reward.
    #[serde(default = "defaults::genesis_config_online_max_threshold")]
    pub online_max_threshold: [i32; 2usize],
    ///Online minimum threshold below which validator doesn't receive reward.
    #[serde(default = "defaults::genesis_config_online_min_threshold")]
    pub online_min_threshold: [i32; 2usize],
    ///Protocol treasury rate
    pub protocol_reward_rate: [i32; 2usize],
    ///Protocol treasury account
    pub protocol_treasury_account: AccountId,
    ///Threshold of stake that needs to indicate that they ready for upgrade.
    #[serde(default = "defaults::genesis_config_protocol_upgrade_stake_threshold")]
    pub protocol_upgrade_stake_threshold: [i32; 2usize],
    ///Protocol version that this genesis works with.
    pub protocol_version: u32,
    ///Layout information regarding how to split accounts to shards
    #[serde(default = "defaults::genesis_config_shard_layout")]
    pub shard_layout: ShardLayout,
    /**If true, shuffle the chunk producers across shards. In other words, if
the shard assignments were `[S_0, S_1, S_2, S_3]` where `S_i` represents
the set of chunk producers for shard `i`, if this flag were true, the
shard assignments might become, for example, `[S_2, S_0, S_3, S_1]`.*/
    #[serde(default)]
    pub shuffle_shard_assignment_for_chunk_producers: bool,
    ///Number of target chunk validator mandates for each shard.
    #[serde(default = "defaults::default_u64::<u64, 68>")]
    pub target_validator_mandates_per_shard: u64,
    ///Total supply of tokens at genesis.
    pub total_supply: NearToken,
    ///Number of blocks for which a given transaction is valid
    pub transaction_validity_period: u64,
    /**This is only for test purposes. We hard code some configs for mainnet and testnet
in AllEpochConfig, and we want to have a way to test that code path. This flag is for that.
If set to true, the node will use the same config override path as mainnet and testnet.*/
    #[serde(default)]
    pub use_production_config: bool,
    ///List of initial validators.
    pub validators: ::std::vec::Vec<AccountInfo>,
}
///`GenesisConfigRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct GenesisConfigRequest(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for GenesisConfigRequest {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<GenesisConfigRequest>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: GenesisConfigRequest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for GenesisConfigRequest {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`GlobalContractDeployMode`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum GlobalContractDeployMode {
    /**Contract is deployed under its code hash.
Users will be able reference it by that hash.
This effectively makes the contract immutable.*/
    CodeHash,
    /**Contract is deployed under the owner account id.
Users will be able reference it by that account id.
This allows the owner to update the contract for all its users.*/
    AccountId,
}
impl ::std::fmt::Display for GlobalContractDeployMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::CodeHash => f.write_str("CodeHash"),
            Self::AccountId => f.write_str("AccountId"),
        }
    }
}
impl ::std::str::FromStr for GlobalContractDeployMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "CodeHash" => Ok(Self::CodeHash),
            "AccountId" => Ok(Self::AccountId),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for GlobalContractDeployMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for GlobalContractDeployMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for GlobalContractDeployMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`GlobalContractIdentifier`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum GlobalContractIdentifier {
    #[serde(rename = "hash")]
    Hash(CryptoHash),
    #[serde(rename = "account_id")]
    AccountId(AccountId),
}
impl ::std::convert::From<CryptoHash> for GlobalContractIdentifier {
    fn from(value: CryptoHash) -> Self {
        Self::Hash(value)
    }
}
impl ::std::convert::From<AccountId> for GlobalContractIdentifier {
    fn from(value: AccountId) -> Self {
        Self::AccountId(value)
    }
}
///`GlobalContractIdentifierView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum GlobalContractIdentifierView {
    #[serde(rename = "hash")]
    Hash(CryptoHash),
    #[serde(rename = "account_id")]
    AccountId(AccountId),
}
impl ::std::convert::From<CryptoHash> for GlobalContractIdentifierView {
    fn from(value: CryptoHash) -> Self {
        Self::Hash(value)
    }
}
impl ::std::convert::From<AccountId> for GlobalContractIdentifierView {
    fn from(value: AccountId) -> Self {
        Self::AccountId(value)
    }
}
///`HostError`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum HostError {
    ///String encoding is bad UTF-16 sequence
    #[serde(rename = "BadUTF16")]
    BadUtf16,
    ///String encoding is bad UTF-8 sequence
    #[serde(rename = "BadUTF8")]
    BadUtf8,
    ///Exceeded the prepaid gas
    GasExceeded,
    ///Exceeded the maximum amount of gas allowed to burn per contract
    GasLimitExceeded,
    ///Exceeded the account balance
    BalanceExceeded,
    ///Tried to call an empty method name
    EmptyMethodName,
    ///Smart contract panicked
    GuestPanic { panic_msg: ::std::string::String },
    ///IntegerOverflow happened during a contract execution
    IntegerOverflow,
    ///`promise_idx` does not correspond to existing promises
    InvalidPromiseIndex { promise_idx: u64 },
    ///Actions can only be appended to non-joint promise.
    CannotAppendActionToJointPromise,
    ///Returning joint promise is currently prohibited
    CannotReturnJointPromise,
    ///Accessed invalid promise result index
    InvalidPromiseResultIndex { result_idx: u64 },
    ///Accessed invalid register id
    InvalidRegisterId { register_id: u64 },
    ///Iterator `iterator_index` was invalidated after its creation by performing a mutable operation on trie
    IteratorWasInvalidated { iterator_index: u64 },
    ///Accessed memory outside the bounds
    MemoryAccessViolation,
    ///VM Logic returned an invalid receipt index
    InvalidReceiptIndex { receipt_index: u64 },
    ///Iterator index `iterator_index` does not exist
    InvalidIteratorIndex { iterator_index: u64 },
    ///VM Logic returned an invalid account id
    InvalidAccountId,
    ///VM Logic returned an invalid method name
    InvalidMethodName,
    ///VM Logic provided an invalid public key
    InvalidPublicKey,
    ///`method_name` is not allowed in view calls
    ProhibitedInView { method_name: ::std::string::String },
    ///The total number of logs will exceed the limit.
    NumberOfLogsExceeded { limit: u64 },
    ///The storage key length exceeded the limit.
    KeyLengthExceeded { length: u64, limit: u64 },
    ///The storage value length exceeded the limit.
    ValueLengthExceeded { length: u64, limit: u64 },
    ///The total log length exceeded the limit.
    TotalLogLengthExceeded { length: u64, limit: u64 },
    ///The maximum number of promises within a FunctionCall exceeded the limit.
    NumberPromisesExceeded { limit: u64, number_of_promises: u64 },
    ///The maximum number of input data dependencies exceeded the limit.
    NumberInputDataDependenciesExceeded {
        limit: u64,
        number_of_input_data_dependencies: u64,
    },
    ///The returned value length exceeded the limit.
    ReturnedValueLengthExceeded { length: u64, limit: u64 },
    ///The contract size for DeployContract action exceeded the limit.
    ContractSizeExceeded { limit: u64, size: u64 },
    ///The host function was deprecated.
    Deprecated { method_name: ::std::string::String },
    ///General errors for ECDSA recover.
    #[serde(rename = "ECRecoverError")]
    EcRecoverError { msg: ::std::string::String },
    /**Invalid input to alt_bn128 family of functions (e.g., point which isn't
on the curve).*/
    AltBn128InvalidInput { msg: ::std::string::String },
    /**Invalid input to ed25519 signature verification function (e.g. signature cannot be
derived from bytes).*/
    Ed25519VerifyInvalidInput { msg: ::std::string::String },
    /**Input length mismatch for p256 signature verification (signature is not 64
bytes or public key is not 33 bytes). Parse failures of otherwise
well-sized inputs return 0 from the host function instead of aborting.*/
    P256VerifyInvalidInput { msg: ::std::string::String },
    /**Input length mismatch for ML-DSA-65 signature verification (signature is
not 3309 bytes or public key is not 1952 bytes). Parse failures of
otherwise well-sized inputs return 0 from the host function instead of
aborting.*/
    MlDsaVerifyInvalidInput { msg: ::std::string::String },
    ///`method_name` is not allowed in external contract calls, or in the receipts they lead to
    ProhibitedInExternalCall { method_name: ::std::string::String },
    ///An external contract call has an attached deposit, which it cannot have
    DepositInExternalCall,
}
///`IndexerChunkView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IndexerChunkView {
    pub author: AccountId,
    pub header: ChunkHeaderView,
    ///Receipts that were processed instantly in the same chunk they were created.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub instant_receipts: ::std::vec::Vec<ReceiptView>,
    /**Receipts generated in this chunk from transactions with `signer_id`
equal to `receiver_id`.*/
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub local_receipts: ::std::vec::Vec<ReceiptView>,
    /**Represents receipts generated by execution of the previous chunk.
Note that those are not the receipts executed by this chunk or even
targeting that shard.*/
    pub receipts: ::std::vec::Vec<ReceiptView>,
    pub transactions: ::std::vec::Vec<IndexerTransactionWithOutcome>,
}
///`IndexerExecutionOutcomeWithOptionalReceipt`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IndexerExecutionOutcomeWithOptionalReceipt {
    pub execution_outcome: ExecutionOutcomeWithIdView,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub receipt: ::std::option::Option<ReceiptView>,
}
///`IndexerExecutionOutcomeWithReceipt`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IndexerExecutionOutcomeWithReceipt {
    pub execution_outcome: ExecutionOutcomeWithIdView,
    pub receipt: ReceiptView,
}
///`IndexerShard`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IndexerShard {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk: ::std::option::Option<IndexerChunkView>,
    pub receipt_execution_outcomes: ::std::vec::Vec<IndexerExecutionOutcomeWithReceipt>,
    pub shard_id: ShardId,
    pub state_changes: ::std::vec::Vec<StateChangeWithCauseView>,
}
///`IndexerTransactionWithOutcome`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct IndexerTransactionWithOutcome {
    pub outcome: IndexerExecutionOutcomeWithOptionalReceipt,
    pub transaction: TransactionEnvelopeView,
}
///`InvalidAccessKeyError`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum InvalidAccessKeyError {
    ///The access key identified by the `public_key` doesn't exist for the account
    AccessKeyNotFound { account_id: AccountId, public_key: PublicKey },
    ///Transaction `receiver_id` doesn't match the access key receiver_id
    ReceiverMismatch { ak_receiver: ::std::string::String, tx_receiver: AccountId },
    ///Transaction method name isn't allowed by the access key
    MethodNameMismatch { method_name: ::std::string::String },
    ///Transaction requires a full permission access key.
    RequiresFullAccess,
    ///Access Key does not have enough allowance to cover transaction cost
    NotEnoughAllowance {
        account_id: AccountId,
        allowance: NearToken,
        cost: NearToken,
        public_key: PublicKey,
    },
    ///Having a deposit with a function call action is not allowed with a function call access key.
    DepositWithFunctionCall,
    /**A plain access key nonce does not select one of the gas key's nonces.
`DelegateV2` was intended to carry a gas key nonce, however gas key
meta transactions are disabled. See `ProtocolFeature::RejectDelegateV2`.*/
    DelegateActionRequiresNonGasKey,
    ///A delegate action with a gas key nonce must be signed by a gas key.
    DelegateActionRequiresGasKey,
}
///An error happened during TX execution
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum InvalidTxError {
    ///Happens if a wrong AccessKey used or AccessKey has not enough permissions
    InvalidAccessKeyError(InvalidAccessKeyError),
    ///TX signer_id is not a valid [`AccountId`]
    InvalidSignerId { signer_id: ::std::string::String },
    ///TX signer_id is not found in a storage
    SignerDoesNotExist { signer_id: AccountId },
    ///Transaction nonce must be strictly greater than `account[access_key].nonce`.
    InvalidNonce { ak_nonce: u64, tx_nonce: u64 },
    ///Transaction nonce is larger than the upper bound given by the block height
    NonceTooLarge { tx_nonce: u64, upper_bound: u64 },
    ///TX receiver_id is not a valid AccountId
    InvalidReceiverId { receiver_id: ::std::string::String },
    ///TX signature is not valid
    InvalidSignature,
    ///Account does not have enough balance to cover TX cost
    NotEnoughBalance { balance: NearToken, cost: NearToken, signer_id: AccountId },
    ///Signer account doesn't have enough balance after transaction.
    LackBalanceForState {
        ///Required balance to cover the state.
        amount: NearToken,
        ///An account which doesn't have enough balance to cover storage.
        signer_id: AccountId,
    },
    ///An integer overflow occurred during transaction cost estimation.
    CostOverflow,
    ///Transaction parent block hash doesn't belong to the current chain
    InvalidChain,
    ///Transaction has expired
    Expired,
    ///An error occurred while validating actions of a Transaction.
    ActionsValidation(ActionsValidationError),
    ///The size of serialized transaction exceeded the limit.
    TransactionSizeExceeded { limit: u64, size: u64 },
    ///Transaction version is invalid.
    InvalidTransactionVersion,
    StorageError(StorageError),
    /**The receiver shard of the transaction is too congested to accept new
transactions at the moment.*/
    ShardCongested {
        ///A value between 0 (no congestion) and 1 (max congestion).
        congestion_level: f64,
        ///The congested shard.
        shard_id: u32,
    },
    /**The receiver shard of the transaction missed several chunks and rejects
new transaction until it can make progress again.*/
    ShardStuck {
        ///The number of blocks since the last included chunk of the shard.
        missed_chunks: u64,
        ///The shard that fails making progress.
        shard_id: u32,
    },
    /**Transaction is specifying an invalid nonce index. Gas key transactions
must have a nonce_index in valid range, regular transactions must not.*/
    InvalidNonceIndex {
        ///Number of nonces supported by the key. 0 means no nonce_index allowed (regular key).
        num_nonces: u16,
        ///The nonce_index from the transaction (None if missing).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        tx_nonce_index: ::std::option::Option<u16>,
    },
    ///Gas key does not have enough balance to cover gas costs.
    NotEnoughGasKeyBalance { balance: NearToken, cost: NearToken, signer_id: AccountId },
    /**Gas key transaction failed because the account could not cover the deposit cost.
Gas is still charged from the gas key in this case.*/
    NotEnoughBalanceForDeposit {
        balance: NearToken,
        cost: NearToken,
        reason: DepositCostFailureReason,
        signer_id: AccountId,
    },
    ///The target of an external contract call has no contract, or no account.
    ContractNotFound { contract_id: AccountId },
    /**An external contract call didn't run because the chunk's external calls reached one of
their shares of the chunk's limits.*/
    ExternalCallChunkShareReached {
        /**The share that was reached: what the chunk's earlier external calls used, and the
share.*/
        share: ExternalCallChunkLimit,
    },
}
impl ::std::convert::From<InvalidAccessKeyError> for InvalidTxError {
    fn from(value: InvalidAccessKeyError) -> Self {
        Self::InvalidAccessKeyError(value)
    }
}
impl ::std::convert::From<ActionsValidationError> for InvalidTxError {
    fn from(value: ActionsValidationError) -> Self {
        Self::ActionsValidation(value)
    }
}
impl ::std::convert::From<StorageError> for InvalidTxError {
    fn from(value: StorageError) -> Self {
        Self::StorageError(value)
    }
}
/**Information about a Producer: its account name, peer_id and a list of connected peers that
the node can use to send message for this producer.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct KnownProducerView {
    pub account_id: AccountId,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub next_hops: ::std::option::Option<::std::vec::Vec<PublicKey>>,
    pub peer_id: PublicKey,
}
///`LightClientBlockLiteView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LightClientBlockLiteView {
    pub inner_lite: BlockHeaderInnerLiteView,
    pub inner_rest_hash: CryptoHash,
    pub prev_block_hash: CryptoHash,
}
/**Describes limits for VM and Runtime.
TODO #4139: consider switching to strongly-typed wrappers instead of raw quantities*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LimitConfig {
    /**The initial number of memory pages.
NOTE: It's not a limiter itself, but it's a value we use for initial_memory_pages.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub initial_memory_pages: ::std::option::Option<u32>,
    ///Max number of actions per receipt.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_actions_per_receipt: ::std::option::Option<u64>,
    ///Max length of arguments in a function call action.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_arguments_length: ::std::option::Option<u64>,
    /**If present, stores max total number of basic blocks across all functions in a contract.
This caps total compilation time for a contract.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_blocks_per_contract: ::std::option::Option<u64>,
    /**If present, stores max number of basic blocks (block/loop/if) in a single function.
This caps per-function compilation time in Cranelift.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_blocks_per_function: ::std::option::Option<u64>,
    ///Max contract size
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_contract_size: ::std::option::Option<u64>,
    /**Max number of `DeployContract` and `DeployGlobalContract` actions
combined within a single receipt.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_deploy_actions_per_receipt: ::std::option::Option<u64>,
    ///If present, stores max number of elements in a single contract's table
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_elements_per_contract_table: ::std::option::Option<u32>,
    ///If present, stores max byte size of a single function body in a contract
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_function_body_size: ::std::option::Option<u64>,
    ///If present, stores max number of functions in one contract
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_functions_number_per_contract: ::std::option::Option<u64>,
    ///Max amount of gas that can be used, excluding gas attached to promises.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_gas_burnt: ::std::option::Option<NearGas>,
    /**Max amount of gas that can be burnt by an external contract call,
excluding gas attached to promises.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_gas_burnt_external: ::std::option::Option<NearGas>,
    /**Max number of gas key nonces the `AddKey` actions in one receipt may add,
in total, including the actions inside a delegate action.

Each nonce adds to the receipt's execution fees and so to its congestion
gas, but the send fee does not depend on the number of nonces.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_gas_key_nonces_added_per_receipt: ::std::option::Option<u64>,
    /**Max number of gas key nonces the actions in one receipt may remove, in
total. Checked at execution, because the count comes from state.

Removals are charged as compute only, and the chunk compute limit is
checked between receipts, so without this bound one receipt can use
many times the chunk compute limit.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_gas_key_nonces_removed_per_receipt: ::std::option::Option<u64>,
    /**If present, stores max number of globals (entries in the wasm global
section) a contract may declare.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_globals_per_contract: ::std::option::Option<u64>,
    /**If present, stores max byte size of the wasm code after gas instrumentation.
This prevents Cranelift's 24-bit SSA counter from overflowing on
pathologically large contracts.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_instrumented_code_size: ::std::option::Option<u64>,
    ///Max length of any method name (without terminating character).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_length_method_name: ::std::option::Option<u64>,
    ///Max length of returned data
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_length_returned_data: ::std::option::Option<u64>,
    ///Max storage key size
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_length_storage_key: ::std::option::Option<u64>,
    ///Max storage value size
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_length_storage_value: ::std::option::Option<u64>,
    ///If present, stores max number of locals declared globally in one contract
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_locals_per_contract: ::std::option::Option<u64>,
    ///What is the maximal memory pages amount is allowed to have for a contract.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_memory_pages: ::std::option::Option<u32>,
    /**Max total length of all method names (including terminating character) for a function call
permission access key.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_number_bytes_method_names: ::std::option::Option<u64>,
    ///Max number of input data dependencies
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_number_input_data_dependencies: ::std::option::Option<u64>,
    ///Maximum number of log entries.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_number_logs: ::std::option::Option<u64>,
    /**Maximum number of registers that can be used simultaneously.

Note that due to an implementation quirk [read: a bug] in VMLogic, if we
have this number of registers, no subsequent writes to the registers
will succeed even if they replace an existing register.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_number_registers: ::std::option::Option<u64>,
    /**If present, stores the max operand stack size (in bytes) at any point
during the execution of a single function. Per-function: not summed
across recursion. Computed by `finite_wasm::max_stack`.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_operand_stack_bytes_per_function: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_params_per_contract: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_params_per_function: ::std::option::Option<u64>,
    ///Max number of promises that a function call can create
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_promises_per_function_call_action: ::std::option::Option<u64>,
    ///Max receipt size
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_receipt_size: ::std::option::Option<u64>,
    /**Max combined size (in bytes) of the resolved promise inputs a single
receipt may consume.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_receipt_total_input_size: ::std::option::Option<u64>,
    ///Maximum number of bytes that can be stored in a single register.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_register_size: ::std::option::Option<u64>,
    /**How tall the stack is allowed to grow?

See <https://wiki.parity.io/WebAssembly-StackHeight> to find out how the stack frame cost
is calculated.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_stack_height: ::std::option::Option<u32>,
    /**Max number of storage entries the `DeterministicStateInit` and
`UniversalStateInit` actions in one receipt may carry, in total.

Each entry costs `..._state_init_per_entry` to execute, which is counted
into the receipt's congestion gas whether or not it is ever burnt. Without
a cap one receipt reserves several times `max_congestion_outgoing_gas`,
pinning the sending shard at full outgoing congestion, which stops it
accepting transactions.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_state_init_entries: ::std::option::Option<u64>,
    ///If present, stores max number of tables declared globally in one contract
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_tables_per_contract: ::std::option::Option<u32>,
    ///Maximum total length in bytes of all log messages.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_total_log_length: ::std::option::Option<u64>,
    ///Max total prepaid gas for all function call actions per receipt.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_total_prepaid_gas: ::std::option::Option<NearGas>,
    ///Max transaction size
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_transaction_size: ::std::option::Option<u64>,
    /**If present, stores max number of entries in the wasm type section that
a contract may declare.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_types_per_contract: ::std::option::Option<u64>,
    /**Max number of access keys the `UniversalStateInit` actions in one receipt
may commit to, in total.

Each committed key is priced as a full `AddKey`, at the send rate, so the
whole cost lands when a transaction is converted to a receipt. Without a
cap one transaction converts for more gas than a chunk has, and since
conversion happens before anything is charged, transaction selection
admits it anyway. The bound is per receipt because a receipt can carry
many byte-identical copies of a state init and pays for each of them.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_universal_state_init_keys: ::std::option::Option<u64>,
    ///Maximum number of bytes for payload passed over a yield resume.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_yield_payload_size: ::std::option::Option<u64>,
    ///If present, requires at least this many bytes of contract code per local.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_contract_size_per_local: ::std::option::Option<u64>,
    ///Hard limit on the size of storage proof generated while executing a single receipt.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub per_receipt_storage_proof_size_limit: ::std::option::Option<u32>,
    ///Limit of memory used by registers.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub registers_memory_limit: ::std::option::Option<u64>,
    ///Number of blocks after which a yielded promise times out.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub yield_timeout_length_in_blocks: ::std::option::Option<u64>,
}
impl ::std::default::Default for LimitConfig {
    fn default() -> Self {
        Self {
            initial_memory_pages: Default::default(),
            max_actions_per_receipt: Default::default(),
            max_arguments_length: Default::default(),
            max_blocks_per_contract: Default::default(),
            max_blocks_per_function: Default::default(),
            max_contract_size: Default::default(),
            max_deploy_actions_per_receipt: Default::default(),
            max_elements_per_contract_table: Default::default(),
            max_function_body_size: Default::default(),
            max_functions_number_per_contract: Default::default(),
            max_gas_burnt: Default::default(),
            max_gas_burnt_external: Default::default(),
            max_gas_key_nonces_added_per_receipt: Default::default(),
            max_gas_key_nonces_removed_per_receipt: Default::default(),
            max_globals_per_contract: Default::default(),
            max_instrumented_code_size: Default::default(),
            max_length_method_name: Default::default(),
            max_length_returned_data: Default::default(),
            max_length_storage_key: Default::default(),
            max_length_storage_value: Default::default(),
            max_locals_per_contract: Default::default(),
            max_memory_pages: Default::default(),
            max_number_bytes_method_names: Default::default(),
            max_number_input_data_dependencies: Default::default(),
            max_number_logs: Default::default(),
            max_number_registers: Default::default(),
            max_operand_stack_bytes_per_function: Default::default(),
            max_params_per_contract: Default::default(),
            max_params_per_function: Default::default(),
            max_promises_per_function_call_action: Default::default(),
            max_receipt_size: Default::default(),
            max_receipt_total_input_size: Default::default(),
            max_register_size: Default::default(),
            max_stack_height: Default::default(),
            max_state_init_entries: Default::default(),
            max_tables_per_contract: Default::default(),
            max_total_log_length: Default::default(),
            max_total_prepaid_gas: Default::default(),
            max_transaction_size: Default::default(),
            max_types_per_contract: Default::default(),
            max_universal_state_init_keys: Default::default(),
            max_yield_payload_size: Default::default(),
            min_contract_size_per_local: Default::default(),
            per_receipt_storage_proof_size_limit: Default::default(),
            registers_memory_limit: Default::default(),
            yield_timeout_length_in_blocks: Default::default(),
        }
    }
}
///`LogSummaryStyle`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum LogSummaryStyle {
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "colored")]
    Colored,
}
impl ::std::fmt::Display for LogSummaryStyle {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Plain => f.write_str("plain"),
            Self::Colored => f.write_str("colored"),
        }
    }
}
impl ::std::str::FromStr for LogSummaryStyle {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "plain" => Ok(Self::Plain),
            "colored" => Ok(Self::Colored),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LogSummaryStyle {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for LogSummaryStyle {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LogSummaryStyle {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`MerklePathItem`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MerklePathItem {
    pub direction: Direction,
    pub hash: CryptoHash,
}
///`MethodResolveError`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum MethodResolveError {
    MethodEmptyName,
    MethodNotFound,
    MethodInvalidSignature,
}
impl ::std::fmt::Display for MethodResolveError {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::MethodEmptyName => f.write_str("MethodEmptyName"),
            Self::MethodNotFound => f.write_str("MethodNotFound"),
            Self::MethodInvalidSignature => f.write_str("MethodInvalidSignature"),
        }
    }
}
impl ::std::str::FromStr for MethodResolveError {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "MethodEmptyName" => Ok(Self::MethodEmptyName),
            "MethodNotFound" => Ok(Self::MethodNotFound),
            "MethodInvalidSignature" => Ok(Self::MethodInvalidSignature),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MethodResolveError {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for MethodResolveError {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MethodResolveError {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`MissingTrieValue`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MissingTrieValue {
    pub context: MissingTrieValueContext,
    pub hash: CryptoHash,
}
///Contexts in which `StorageError::MissingTrieValue` error might occur.
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum MissingTrieValueContext {
    ///Missing trie value when reading from TrieIterator.
    TrieIterator,
    ///Missing trie value when reading from TriePrefetchingStorage.
    TriePrefetchingStorage,
    ///Missing trie value when reading from TrieMemoryPartialStorage.
    TrieMemoryPartialStorage,
    ///Missing trie value when reading from TrieStorage.
    TrieStorage,
}
impl ::std::fmt::Display for MissingTrieValueContext {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::TrieIterator => f.write_str("TrieIterator"),
            Self::TriePrefetchingStorage => f.write_str("TriePrefetchingStorage"),
            Self::TrieMemoryPartialStorage => f.write_str("TrieMemoryPartialStorage"),
            Self::TrieStorage => f.write_str("TrieStorage"),
        }
    }
}
impl ::std::str::FromStr for MissingTrieValueContext {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "TrieIterator" => Ok(Self::TrieIterator),
            "TriePrefetchingStorage" => Ok(Self::TriePrefetchingStorage),
            "TrieMemoryPartialStorage" => Ok(Self::TrieMemoryPartialStorage),
            "TrieStorage" => Ok(Self::TrieStorage),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MissingTrieValueContext {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for MissingTrieValueContext {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MissingTrieValueContext {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`MutableConfigValue`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct MutableConfigValue(pub ::std::string::String);
impl ::std::ops::Deref for MutableConfigValue {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MutableConfigValue> for ::std::string::String {
    fn from(value: MutableConfigValue) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for MutableConfigValue {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for MutableConfigValue {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for MutableConfigValue {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`NearGas`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct NearGas(pub u64);
impl ::std::ops::Deref for NearGas {
    type Target = u64;
    fn deref(&self) -> &u64 {
        &self.0
    }
}
impl ::std::convert::From<NearGas> for u64 {
    fn from(value: NearGas) -> Self {
        value.0
    }
}
impl ::std::convert::From<u64> for NearGas {
    fn from(value: u64) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for NearGas {
    type Err = <u64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
impl ::std::convert::TryFrom<&str> for NearGas {
    type Error = <u64 as ::std::str::FromStr>::Err;
    fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<String> for NearGas {
    type Error = <u64 as ::std::str::FromStr>::Err;
    fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::fmt::Display for NearGas {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`NearToken`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct NearToken(pub ::std::string::String);
impl ::std::ops::Deref for NearToken {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<NearToken> for ::std::string::String {
    fn from(value: NearToken) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for NearToken {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for NearToken {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for NearToken {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`NetworkInfoView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NetworkInfoView {
    pub connected_peers: ::std::vec::Vec<PeerInfoView>,
    pub known_producers: ::std::vec::Vec<KnownProducerView>,
    pub num_connected_peers: u32,
    pub peer_max_count: u32,
    pub tier1_accounts_data: ::std::vec::Vec<AccountDataView>,
    pub tier1_accounts_keys: ::std::vec::Vec<PublicKey>,
    pub tier1_connections: ::std::vec::Vec<PeerInfoView>,
}
///`NextEpochValidatorInfo`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NextEpochValidatorInfo {
    pub account_id: AccountId,
    pub public_key: PublicKey,
    pub shards: ::std::vec::Vec<ShardId>,
    pub stake: NearToken,
}
///An Action that can be included in a transaction or receipt, excluding delegate actions. This type represents all possible action types except DelegateAction to prevent infinite recursion in meta-transactions.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum NonDelegateAction {
    /**Create an (sub)account using a transaction `receiver_id` as an ID for
a new account ID must pass validation rules described here
<https://nomicon.io/DataStructures/Account>.*/
    CreateAccount(CreateAccountAction),
    ///Sets a Wasm code to a receiver_id
    DeployContract(DeployContractAction),
    FunctionCall(FunctionCallAction),
    Transfer(TransferAction),
    Stake(StakeAction),
    AddKey(AddKeyAction),
    DeleteKey(DeleteKeyAction),
    DeleteAccount(DeleteAccountAction),
    DeployGlobalContract(DeployGlobalContractAction),
    UseGlobalContract(UseGlobalContractAction),
    DeterministicStateInit(DeterministicStateInitAction),
    TransferToGasKey(TransferToGasKeyAction),
    WithdrawFromGasKey(WithdrawFromGasKeyAction),
    UniversalStateInit(UniversalStateInitAction),
}
impl ::std::convert::From<CreateAccountAction> for NonDelegateAction {
    fn from(value: CreateAccountAction) -> Self {
        Self::CreateAccount(value)
    }
}
impl ::std::convert::From<DeployContractAction> for NonDelegateAction {
    fn from(value: DeployContractAction) -> Self {
        Self::DeployContract(value)
    }
}
impl ::std::convert::From<FunctionCallAction> for NonDelegateAction {
    fn from(value: FunctionCallAction) -> Self {
        Self::FunctionCall(value)
    }
}
impl ::std::convert::From<TransferAction> for NonDelegateAction {
    fn from(value: TransferAction) -> Self {
        Self::Transfer(value)
    }
}
impl ::std::convert::From<StakeAction> for NonDelegateAction {
    fn from(value: StakeAction) -> Self {
        Self::Stake(value)
    }
}
impl ::std::convert::From<AddKeyAction> for NonDelegateAction {
    fn from(value: AddKeyAction) -> Self {
        Self::AddKey(value)
    }
}
impl ::std::convert::From<DeleteKeyAction> for NonDelegateAction {
    fn from(value: DeleteKeyAction) -> Self {
        Self::DeleteKey(value)
    }
}
impl ::std::convert::From<DeleteAccountAction> for NonDelegateAction {
    fn from(value: DeleteAccountAction) -> Self {
        Self::DeleteAccount(value)
    }
}
impl ::std::convert::From<DeployGlobalContractAction> for NonDelegateAction {
    fn from(value: DeployGlobalContractAction) -> Self {
        Self::DeployGlobalContract(value)
    }
}
impl ::std::convert::From<UseGlobalContractAction> for NonDelegateAction {
    fn from(value: UseGlobalContractAction) -> Self {
        Self::UseGlobalContract(value)
    }
}
impl ::std::convert::From<DeterministicStateInitAction> for NonDelegateAction {
    fn from(value: DeterministicStateInitAction) -> Self {
        Self::DeterministicStateInit(value)
    }
}
impl ::std::convert::From<TransferToGasKeyAction> for NonDelegateAction {
    fn from(value: TransferToGasKeyAction) -> Self {
        Self::TransferToGasKey(value)
    }
}
impl ::std::convert::From<WithdrawFromGasKeyAction> for NonDelegateAction {
    fn from(value: WithdrawFromGasKeyAction) -> Self {
        Self::WithdrawFromGasKey(value)
    }
}
impl ::std::convert::From<UniversalStateInitAction> for NonDelegateAction {
    fn from(value: UniversalStateInitAction) -> Self {
        Self::UniversalStateInit(value)
    }
}
///Controls how the transaction nonce is validated against the access key nonce.
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum NonceMode {
    ///Any nonce strictly greater than the current access key nonce (default behavior).
    #[serde(rename = "monotonic")]
    Monotonic,
    ///Nonce must be exactly `ak_nonce + 1` (sequential ordering).
    #[serde(rename = "strict")]
    Strict,
}
impl ::std::fmt::Display for NonceMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Monotonic => f.write_str("monotonic"),
            Self::Strict => f.write_str("strict"),
        }
    }
}
impl ::std::str::FromStr for NonceMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "monotonic" => Ok(Self::Monotonic),
            "strict" => Ok(Self::Strict),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for NonceMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for NonceMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for NonceMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`OptionalCryptoHash`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct OptionalCryptoHash(pub ::std::option::Option<CryptoHash>);
impl ::std::ops::Deref for OptionalCryptoHash {
    type Target = ::std::option::Option<CryptoHash>;
    fn deref(&self) -> &::std::option::Option<CryptoHash> {
        &self.0
    }
}
impl ::std::convert::From<OptionalCryptoHash> for ::std::option::Option<CryptoHash> {
    fn from(value: OptionalCryptoHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<CryptoHash>> for OptionalCryptoHash {
    fn from(value: ::std::option::Option<CryptoHash>) -> Self {
        Self(value)
    }
}
///Peer id is the public key.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PeerId(pub PublicKey);
impl ::std::ops::Deref for PeerId {
    type Target = PublicKey;
    fn deref(&self) -> &PublicKey {
        &self.0
    }
}
impl ::std::convert::From<PeerId> for PublicKey {
    fn from(value: PeerId) -> Self {
        value.0
    }
}
impl ::std::convert::From<PublicKey> for PeerId {
    fn from(value: PublicKey) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for PeerId {
    type Err = <PublicKey as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
impl ::std::convert::TryFrom<&str> for PeerId {
    type Error = <PublicKey as ::std::str::FromStr>::Err;
    fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<String> for PeerId {
    type Error = <PublicKey as ::std::str::FromStr>::Err;
    fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::fmt::Display for PeerId {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`PeerInfoView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PeerInfoView {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub account_id: ::std::option::Option<AccountId>,
    pub addr: ::std::string::String,
    pub archival: bool,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_hash: ::std::option::Option<CryptoHash>,
    pub connection_established_time_millis: u64,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub height: ::std::option::Option<u64>,
    pub is_highest_block_invalid: bool,
    pub is_outbound_peer: bool,
    pub last_time_peer_requested_millis: u64,
    pub last_time_received_message_millis: u64,
    ///Connection nonce.
    pub nonce: u64,
    pub peer_id: PublicKey,
    pub received_bytes_per_sec: u64,
    pub sent_bytes_per_sec: u64,
    pub tracked_shards: ::std::vec::Vec<ShardId>,
}
///Error that can occur while preparing or executing Wasm smart-contract.
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PrepareError {
    ///Error happened while serializing the module.
    Serialization,
    ///Error happened while deserializing the module.
    Deserialization,
    ///Internal memory declaration has been found in the module.
    InternalMemoryDeclared,
    /**Gas instrumentation failed.

This most likely indicates the module isn't valid.*/
    GasInstrumentation,
    /**Stack instrumentation failed.

This  most likely indicates the module isn't valid.*/
    StackHeightInstrumentation,
    /**Error happened during instantiation.

This might indicate that `start` function trapped, or module isn't
instantiable and/or un-linkable.*/
    Instantiate,
    ///Error creating memory.
    Memory,
    ///Contract contains too many functions.
    TooManyFunctions,
    ///Contract contains too many locals.
    TooManyLocals,
    ///Contract contains too many tables.
    TooManyTables,
    ///Contract contains too many table elements.
    TooManyTableElements,
    ///A function body in the contract exceeds the size limit.
    FunctionBodyTooLarge,
    ///The instrumented code exceeds the size limit.
    InstrumentedCodeTooLarge,
    ///A function contains too many basic blocks.
    TooManyBlocksPerFunction,
    ///A contract contains too many basic blocks.
    TooManyBlocksPerContract,
    ///Contract declares too many entries in the wasm type section.
    TooManyTypes,
    ///All contract functions combined have more than `max_params_per_contract` parameters.
    TooManyParamsPerFunction,
    ///A function has more than `max_params_per_function` parameters.
    TooManyParamsPerContract,
    /**A function's max operand-stack size (in bytes) exceeds
`max_operand_stack_bytes_per_function`.*/
    OperandStackTooLarge,
    ///Contract declares too many entries in the wasm global section.
    TooManyGlobals,
}
impl ::std::fmt::Display for PrepareError {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Serialization => f.write_str("Serialization"),
            Self::Deserialization => f.write_str("Deserialization"),
            Self::InternalMemoryDeclared => f.write_str("InternalMemoryDeclared"),
            Self::GasInstrumentation => f.write_str("GasInstrumentation"),
            Self::StackHeightInstrumentation => f.write_str("StackHeightInstrumentation"),
            Self::Instantiate => f.write_str("Instantiate"),
            Self::Memory => f.write_str("Memory"),
            Self::TooManyFunctions => f.write_str("TooManyFunctions"),
            Self::TooManyLocals => f.write_str("TooManyLocals"),
            Self::TooManyTables => f.write_str("TooManyTables"),
            Self::TooManyTableElements => f.write_str("TooManyTableElements"),
            Self::FunctionBodyTooLarge => f.write_str("FunctionBodyTooLarge"),
            Self::InstrumentedCodeTooLarge => f.write_str("InstrumentedCodeTooLarge"),
            Self::TooManyBlocksPerFunction => f.write_str("TooManyBlocksPerFunction"),
            Self::TooManyBlocksPerContract => f.write_str("TooManyBlocksPerContract"),
            Self::TooManyTypes => f.write_str("TooManyTypes"),
            Self::TooManyParamsPerFunction => f.write_str("TooManyParamsPerFunction"),
            Self::TooManyParamsPerContract => f.write_str("TooManyParamsPerContract"),
            Self::OperandStackTooLarge => f.write_str("OperandStackTooLarge"),
            Self::TooManyGlobals => f.write_str("TooManyGlobals"),
        }
    }
}
impl ::std::str::FromStr for PrepareError {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Serialization" => Ok(Self::Serialization),
            "Deserialization" => Ok(Self::Deserialization),
            "InternalMemoryDeclared" => Ok(Self::InternalMemoryDeclared),
            "GasInstrumentation" => Ok(Self::GasInstrumentation),
            "StackHeightInstrumentation" => Ok(Self::StackHeightInstrumentation),
            "Instantiate" => Ok(Self::Instantiate),
            "Memory" => Ok(Self::Memory),
            "TooManyFunctions" => Ok(Self::TooManyFunctions),
            "TooManyLocals" => Ok(Self::TooManyLocals),
            "TooManyTables" => Ok(Self::TooManyTables),
            "TooManyTableElements" => Ok(Self::TooManyTableElements),
            "FunctionBodyTooLarge" => Ok(Self::FunctionBodyTooLarge),
            "InstrumentedCodeTooLarge" => Ok(Self::InstrumentedCodeTooLarge),
            "TooManyBlocksPerFunction" => Ok(Self::TooManyBlocksPerFunction),
            "TooManyBlocksPerContract" => Ok(Self::TooManyBlocksPerContract),
            "TooManyTypes" => Ok(Self::TooManyTypes),
            "TooManyParamsPerFunction" => Ok(Self::TooManyParamsPerFunction),
            "TooManyParamsPerContract" => Ok(Self::TooManyParamsPerContract),
            "OperandStackTooLarge" => Ok(Self::OperandStackTooLarge),
            "TooManyGlobals" => Ok(Self::TooManyGlobals),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PrepareError {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for PrepareError {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PrepareError {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Configures whether the node checks the next or the next next epoch for network version compatibility.
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProtocolVersionCheckConfig {
    Next,
    NextNext,
}
impl ::std::fmt::Display for ProtocolVersionCheckConfig {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Next => f.write_str("Next"),
            Self::NextNext => f.write_str("NextNext"),
        }
    }
}
impl ::std::str::FromStr for ProtocolVersionCheckConfig {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Next" => Ok(Self::Next),
            "NextNext" => Ok(Self::NextNext),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProtocolVersionCheckConfig {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for ProtocolVersionCheckConfig {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProtocolVersionCheckConfig {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`PublicKey`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct PublicKey(pub ::std::string::String);
impl ::std::ops::Deref for PublicKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PublicKey> for ::std::string::String {
    fn from(value: PublicKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PublicKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for PublicKey {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for PublicKey {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`PublicKeyHandle`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct PublicKeyHandle(pub ::std::string::String);
impl ::std::ops::Deref for PublicKeyHandle {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PublicKeyHandle> for ::std::string::String {
    fn from(value: PublicKeyHandle) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PublicKeyHandle {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for PublicKeyHandle {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for PublicKeyHandle {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
/**Raw bytes containing borsh-serialized `UniversalStateInit`.

This is the protocol's view of a state init, not a mere transport wrapper: the
account ID is SHA3-256 over exactly these bytes. The typed form is a decoded
*view* of them, used to install the state and to price the action, and it is
never re-serialized to derive an ID. From `CanonicalUniversalStateInit` on, only
the canonical encoding is accepted (see `UniversalStateInit::from_raw_strict`), so
each logical value has one ID.

It also lets an immutable contract pass through a `UniversalStateInit` version it
predates: the bytes travel verbatim, so a version added after the contract was
compiled still works.

Borsh-serializing `RawStateInit` writes a 4-byte length prefix before the
bytes, which is how the `UniversalStateInit` action carries it as a field;
over serde the bytes are base64. Neither is what the account ID hashes: that
is `self.0` alone, never `borsh::to_vec(self)`.*/
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct RawStateInit(pub ::std::string::String);
impl ::std::ops::Deref for RawStateInit {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<RawStateInit> for ::std::string::String {
    fn from(value: RawStateInit) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for RawStateInit {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for RawStateInit {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for RawStateInit {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`ReceiptEnumView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ReceiptEnumView {
    Action {
        actions: ::std::vec::Vec<ActionView>,
        ///What authorized the chain, absent if the receipt doesn't record it
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        authorization_context: ::std::option::Option<AuthorizationContext>,
        ///The protocol version the receipt was created at, absent if the receipt doesn't record it
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        creation_protocol_version: ::std::option::Option<u32>,
        gas_price: NearToken,
        input_data_ids: ::std::vec::Vec<CryptoHash>,
        #[serde(default)]
        is_promise_yield: bool,
        output_data_receivers: ::std::vec::Vec<DataReceiverView>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        refund_to: ::std::option::Option<AccountId>,
        signer_id: AccountId,
        ///The key of the transaction that started the chain, absent in an external call's chain
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        signer_public_key: ::std::option::Option<PublicKey>,
    },
    Data {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        data: ::std::option::Option<::std::string::String>,
        data_id: CryptoHash,
        #[serde(default)]
        is_promise_resume: bool,
    },
    GlobalContractDistribution {
        already_delivered_shards: ::std::vec::Vec<ShardId>,
        code: ::std::string::String,
        id: GlobalContractIdentifier,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        nonce: ::std::option::Option<u64>,
        target_shard: ShardId,
    },
}
///Describes the error for validating a receipt.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ReceiptValidationError {
    ///The `predecessor_id` of a Receipt is not valid.
    InvalidPredecessorId { account_id: ::std::string::String },
    ///The `receiver_id` of a Receipt is not valid.
    InvalidReceiverId { account_id: ::std::string::String },
    ///The `signer_id` of an ActionReceipt is not valid.
    InvalidSignerId { account_id: ::std::string::String },
    ///The `receiver_id` of a DataReceiver within an ActionReceipt is not valid.
    InvalidDataReceiverId { account_id: ::std::string::String },
    ///The length of the returned data exceeded the limit in a DataReceipt.
    ReturnedValueLengthExceeded { length: u64, limit: u64 },
    ///The number of input data dependencies exceeds the limit in an ActionReceipt.
    NumberInputDataDependenciesExceeded {
        limit: u64,
        number_of_input_data_dependencies: u64,
    },
    ///An error occurred while validating actions of an ActionReceipt.
    ActionsValidation(ActionsValidationError),
    ///Receipt is bigger than the limit.
    ReceiptSizeExceeded { limit: u64, size: u64 },
    ///The `refund_to` of an ActionReceipt is not valid.
    InvalidRefundTo { account_id: ::std::string::String },
    ///A `PromiseYield` receipt must have exactly one input data dependency.
    InvalidPromiseYieldInputDataCount { number_of_input_data_dependencies: u64 },
    ///The same input data id is listed more than once in an ActionReceipt.
    DuplicateInputDataId { data_id: CryptoHash },
}
impl ::std::convert::From<ActionsValidationError> for ReceiptValidationError {
    fn from(value: ActionsValidationError) -> Self {
        Self::ActionsValidation(value)
    }
}
///`ReceiptView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReceiptView {
    pub predecessor_id: AccountId,
    ///Deprecated, retained for backward compatibility.
    #[serde(default)]
    pub priority: u64,
    pub receipt: ReceiptEnumView,
    pub receipt_id: CryptoHash,
    pub receiver_id: AccountId,
}
///`RpcBlockRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RpcBlockRequest {
    #[serde(rename = "block_id")]
    BlockId(BlockId),
    #[serde(rename = "finality")]
    Finality(Finality),
    #[serde(rename = "sync_checkpoint")]
    SyncCheckpoint(SyncCheckpoint),
}
impl ::std::convert::From<BlockId> for RpcBlockRequest {
    fn from(value: BlockId) -> Self {
        Self::BlockId(value)
    }
}
impl ::std::convert::From<Finality> for RpcBlockRequest {
    fn from(value: Finality) -> Self {
        Self::Finality(value)
    }
}
impl ::std::convert::From<SyncCheckpoint> for RpcBlockRequest {
    fn from(value: SyncCheckpoint) -> Self {
        Self::SyncCheckpoint(value)
    }
}
///`RpcBlockResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcBlockResponse {
    ///The AccountId of the author of the Block
    pub author: AccountId,
    pub chunks: ::std::vec::Vec<ChunkHeaderView>,
    pub header: BlockHeaderView,
}
///`RpcCallFunctionRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcCallFunctionRequest {
    BlockIdAccountId {
        account_id: AccountId,
        args_base64: FunctionArgs,
        block_id: BlockId,
        method_name: ::std::string::String,
        ///Runs the call as if this were installed, unless the account already has its state.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        state_init: ::std::option::Option<StateInitView>,
    },
    FinalityAccountId {
        account_id: AccountId,
        args_base64: FunctionArgs,
        finality: Finality,
        method_name: ::std::string::String,
        ///Runs the call as if this were installed, unless the account already has its state.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        state_init: ::std::option::Option<StateInitView>,
    },
    SyncCheckpointAccountId {
        account_id: AccountId,
        args_base64: FunctionArgs,
        method_name: ::std::string::String,
        ///Runs the call as if this were installed, unless the account already has its state.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        state_init: ::std::option::Option<StateInitView>,
        sync_checkpoint: SyncCheckpoint,
    },
}
///A result returned by contract method
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcCallFunctionResponse {
    pub block_hash: CryptoHash,
    pub block_height: u64,
    pub logs: ::std::vec::Vec<::std::string::String>,
    pub result: ::std::vec::Vec<u8>,
}
///`RpcChunkRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcChunkRequest {
    BlockShardId { block_id: BlockId, shard_id: ShardId },
    ChunkHash { chunk_id: CryptoHash },
}
///`RpcChunkResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcChunkResponse {
    pub author: AccountId,
    pub header: ChunkHeaderView,
    pub receipts: ::std::vec::Vec<ReceiptView>,
    pub transactions: ::std::vec::Vec<ChunkTransactionView>,
}
///`RpcClientConfigRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RpcClientConfigRequest(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for RpcClientConfigRequest {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<RpcClientConfigRequest>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: RpcClientConfigRequest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for RpcClientConfigRequest {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///ClientConfig where some fields can be updated at runtime.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcClientConfigResponse {
    ///Not clear old data, set `true` for archive nodes.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub archive: ::std::option::Option<bool>,
    ///Behind this horizon header fetch kicks in.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_header_fetch_horizon: ::std::option::Option<u64>,
    ///Duration to check for producing / skipping block.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_production_tracking_delay: ::std::option::Option<MutableConfigValue>,
    ///How long to wait for a state sync block request response
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_request_timeout: ::std::option::Option<[u64; 2usize]>,
    ///Time between check to perform catchup.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub catchup_step_period: ::std::option::Option<[u64; 2usize]>,
    ///Chain id for status.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chain_id: ::std::option::Option<::std::string::String>,
    /**Optional config for the Chunk Distribution Network feature.
If set to `None` then this node does not participate in the Chunk Distribution Network.
Nodes not participating will still function fine, but possibly with higher
latency due to the need of requesting chunks over the peer-to-peer network.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_distribution_network: ::std::option::Option<
        ChunkDistributionNetworkConfig,
    >,
    ///Time between checking to re-request chunks.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_request_retry_period: ::std::option::Option<[u64; 2usize]>,
    ///Number of threads for ChunkValidationActor pool.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_validation_threads: ::std::option::Option<u32>,
    ///Multiplier for the wait time for all chunks to be received.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_wait_mult: ::std::option::Option<MutableConfigValue>,
    /**Height horizon for the chunk cache. A chunk is removed from the cache
if its height + chunks_cache_height_horizon < largest_seen_height.
The default value is given by default_chunks_cache_height_horizon().*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunks_cache_height_horizon: ::std::option::Option<u64>,
    ///Number of threads to execute background migration work in client.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub client_background_migration_threads: ::std::option::Option<u32>,
    /**Configuration for a cloud-based archival writer. If this config is present, the writer is enabled and
writes chunk-related data based on the tracked shards.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub cloud_archival_writer: ::std::option::Option<CloudArchivalWriterConfig>,
    ///If true, the node won't forward transactions to next the chunk producers.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub disable_tx_routing: ::std::option::Option<bool>,
    ///Time between running doomslug timer.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub doomslug_step_period: ::std::option::Option<MutableConfigValue>,
    /**The share of the size limit of the transaction pool that ECCs may fill. Zero keeps ECCs out
of the pool.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ecc_pool_size_share: ::std::option::Option<[i32; 2usize]>,
    /**The share of `produce_chunk_add_transactions_time_limit` that ECCs may take when a chunk is
produced. Signed transactions go first, and ECCs get what they leave of the limit, but no
more than this share of it. If there is no time limit, the share is of the default one.
Zero keeps ECCs out of chunks.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ecc_time_share: ::std::option::Option<MutableConfigValue>,
    /**If true, transactions for the next chunk will be prepared early, right after the previous chunk's
post-state is ready. This can help produce chunks faster, for high-throughput chains.
The current implementation increases latency on low-load chains, which will be fixed in the future.
The default is disabled.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub enable_early_prepare_transactions: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub enable_multiline_logging: ::std::option::Option<bool>,
    ///Re-export storage layer statistics as prometheus metrics.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub enable_statistics_export: ::std::option::Option<bool>,
    ///Epoch length.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub epoch_length: ::std::option::Option<u64>,
    ///Options for epoch sync.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub epoch_sync: ::std::option::Option<EpochSyncConfig>,
    ///Graceful shutdown at expected block height.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub expected_shutdown: ::std::option::Option<MutableConfigValue>,
    ///Garbage collection configuration.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub gc: ::std::option::Option<GcConfig>,
    ///Expected increase of header head height per second during header sync
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub header_sync_expected_height_per_second: ::std::option::Option<u64>,
    ///How much time to wait after initial header sync
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub header_sync_initial_timeout: ::std::option::Option<[u64; 2usize]>,
    ///How much time to wait after some progress is made in header sync
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub header_sync_progress_timeout: ::std::option::Option<[u64; 2usize]>,
    ///How much time to wait before banning a peer in header sync if sync is too slow
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub header_sync_stall_ban_timeout: ::std::option::Option<[u64; 2usize]>,
    ///Period between logging summary information.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub log_summary_period: ::std::option::Option<[u64; 2usize]>,
    ///Enable coloring of the logs
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub log_summary_style: ::std::option::Option<LogSummaryStyle>,
    ///Maximum wait for approvals before producing block.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_block_production_delay: ::std::option::Option<MutableConfigValue>,
    ///Maximum duration before skipping given height.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_block_wait_delay: ::std::option::Option<MutableConfigValue>,
    /**Max burnt gas per view method.  If present, overrides value stored in
genesis file.  The value only affects the RPCs without influencing the
protocol thus changing it per-node doesn’t affect the blockchain.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_gas_burnt_view: ::std::option::Option<NearGas>,
    ///Minimum duration before producing block.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_block_production_delay: ::std::option::Option<MutableConfigValue>,
    ///Minimum number of peers to start syncing.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_num_peers: ::std::option::Option<u32>,
    ///Number of block producer seats
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_block_producer_seats: ::std::option::Option<u64>,
    /**Maximum size of state witnesses in the OrphanStateWitnessPool.

We keep only orphan witnesses which are smaller than this size.
This limits the maximum memory usage of OrphanStateWitnessPool.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub orphan_state_witness_max_size: ::std::option::Option<u64>,
    /**OrphanStateWitnessPool keeps instances of ChunkStateWitness which can't be processed
because the previous block isn't available. The witnesses wait in the pool until the
required block appears. This variable controls how many witnesses can be stored in the pool.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub orphan_state_witness_pool_size: ::std::option::Option<u32>,
    /**Limit the time of adding transactions to a chunk.
A node produces a chunk by adding transactions from the transaction pool until
some limit is reached. This time limit ensures that adding transactions won't take
longer than the specified duration, which helps to produce the chunk quickly.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub produce_chunk_add_transactions_time_limit: ::std::option::Option<
        ::std::string::String,
    >,
    ///Produce empty blocks, use `false` for testing.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub produce_empty_blocks: ::std::option::Option<bool>,
    /**Determines whether client should exit if the protocol version is not supported
for the next or next next epoch.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub protocol_version_check: ::std::option::Option<ProtocolVersionCheckConfig>,
    /**Max `±window` accepted on `EXPERIMENTAL_receipt_to_tx` requests.
Caps caller's `window`. Applies to pre-first-scan `CenterOut`
against caller's literal hint; ancestor scans use
`receipt_to_tx_max_hop_distance` instead. Operators raising this
should also raise `receipt_to_tx_max_hop_distance` so backward reach
matches caller's wider hint scope. Requests with `window` over this
rejected with `WindowTooLarge`.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub receipt_to_tx_max_hint_window: ::std::option::Option<u64>,
    /**Max block-distance ancestor scan walks per hop once any scan in
walk refreshed `current_height`. Subsequent column-miss scans visit
`h, h-1, ..., h-max_hop_distance` from most-recent scan-refreshed
anchor, regardless of column hits between. Anchor included —
same-shard local receipts execute in same block as producing
outcome. Raise if cold archival traffic shows ancestor misses —
gap = scan-refreshed anchor to producer-outcome height of receipt
with missing column row (column hits don't reset anchor). Default
20 (matches `receipt_to_tx_max_hint_window`).*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub receipt_to_tx_max_hop_distance: ::std::option::Option<u64>,
    /**Per-request ceiling on outcome rows the `EXPERIMENTAL_receipt_to_tx`
hint-fallback scanner reads across hops + shards. Caps cold-RocksDB
worst case on unauthenticated public endpoint. Default 20_000.
Operators serving cold archival traffic with deep walks or sparse
outcomes may raise; benchmark first (see TODO in
`view_client_actor.rs`). Mid-scan exhaustion fails with
`BudgetExceeded { scanned, limit }`.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub receipt_to_tx_max_outcomes_per_request: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub resharding_config: ::std::option::Option<MutableConfigValue>,
    ///Listening rpc port for status.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rpc_addr: ::std::option::Option<::std::string::String>,
    /**Save observed instances of invalid ChunkStateWitness to the database in DBCol::InvalidChunkStateWitnesses.
Saving invalid witnesses is useful for analysis and debugging.
This option can cause extra load on the database and is not recommended for production use.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub save_invalid_witnesses: ::std::option::Option<bool>,
    /**Save observed instances of ChunkStateWitness to the database in DBCol::LatestChunkStateWitnesses.
Saving the latest witnesses is useful for analysis and debugging.
This option can cause extra load on the database and is not recommended for production use.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub save_latest_witnesses: ::std::option::Option<bool>,
    ///Whether to persist receipt-to-tx origin mappings to disk or not.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub save_receipt_to_tx: ::std::option::Option<bool>,
    ///Whether to persist state changes on disk or not.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub save_state_changes: ::std::option::Option<bool>,
    /**save_trie_changes should be set to true iff
- archive if false - non-archival nodes need trie changes to perform garbage collection
- archive is true, cold_store is configured and migration to split_storage is finished - node
working in split storage mode needs trie changes in order to do garbage collection on hot.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub save_trie_changes: ::std::option::Option<bool>,
    ///Whether to persist transaction outcomes to disk or not.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub save_tx_outcomes: ::std::option::Option<bool>,
    ///Whether to persist partial chunk parts for untracked shards or not.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub save_untracked_partial_chunks_parts: ::std::option::Option<bool>,
    ///Skip waiting for sync (for testing or single node testnet).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub skip_sync_wait: ::std::option::Option<bool>,
    ///Number of threads for StateRequestActor pool.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_request_server_threads: ::std::option::Option<u32>,
    /**Number of seconds between state requests for view client.
Throttling window for state requests (headers and parts).*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_request_throttle_period: ::std::option::Option<[u64; 2usize]>,
    ///Maximum number of state requests served per throttle period
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_requests_per_throttle_period: ::std::option::Option<u32>,
    ///Options for syncing state.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_sync: ::std::option::Option<StateSyncConfig>,
    ///How long to wait for a response from p2p state sync
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_sync_p2p_timeout: ::std::option::Option<[u64; 2usize]>,
    ///How long to wait after a failed state sync request
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state_sync_retry_backoff: ::std::option::Option<[u64; 2usize]>,
    ///How often to check that we are not out of sync.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sync_check_period: ::std::option::Option<[u64; 2usize]>,
    ///Sync height threshold: below this difference in height don't start syncing.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sync_height_threshold: ::std::option::Option<u64>,
    ///Maximum number of block requests to send to peers to sync
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sync_max_block_requests: ::std::option::Option<u32>,
    ///While syncing, how long to check for each step.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sync_step_period: ::std::option::Option<[u64; 2usize]>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tracked_shards_config: ::std::option::Option<TrackedShardsConfig>,
    /**Limit of the size of per-shard transaction pool measured in bytes. If not set, the size
will be unbounded.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub transaction_pool_size_limit: ::std::option::Option<u64>,
    /**TTL in blocks for gapped strict-nonce transactions in the pool. Transactions with a
nonce gap whose block_hash is older than this many blocks are evicted during
prepare_transactions.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub transaction_pool_strict_nonce_ttl_blocks: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub transaction_request_handler_threads: ::std::option::Option<u32>,
    ///Upper bound of the byte size of contract state that is still viewable. None is no limit
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub trie_viewer_state_size_limit: ::std::option::Option<u64>,
    /**If the node is not a chunk producer within that many blocks, then route
to upcoming chunk producers.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub tx_routing_height_horizon: ::std::option::Option<u64>,
    ///Version of the binary.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<Version>,
    /**Upper bound on the number of access keys returned by a `view_access_key_list`
query.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub view_access_keys_limit: ::std::option::Option<u32>,
    ///Number of threads for ViewClientActor pool.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub view_client_threads: ::std::option::Option<u32>,
}
impl ::std::default::Default for RpcClientConfigResponse {
    fn default() -> Self {
        Self {
            archive: Default::default(),
            block_header_fetch_horizon: Default::default(),
            block_production_tracking_delay: Default::default(),
            block_request_timeout: Default::default(),
            catchup_step_period: Default::default(),
            chain_id: Default::default(),
            chunk_distribution_network: Default::default(),
            chunk_request_retry_period: Default::default(),
            chunk_validation_threads: Default::default(),
            chunk_wait_mult: Default::default(),
            chunks_cache_height_horizon: Default::default(),
            client_background_migration_threads: Default::default(),
            cloud_archival_writer: Default::default(),
            disable_tx_routing: Default::default(),
            doomslug_step_period: Default::default(),
            ecc_pool_size_share: Default::default(),
            ecc_time_share: Default::default(),
            enable_early_prepare_transactions: Default::default(),
            enable_multiline_logging: Default::default(),
            enable_statistics_export: Default::default(),
            epoch_length: Default::default(),
            epoch_sync: Default::default(),
            expected_shutdown: Default::default(),
            gc: Default::default(),
            header_sync_expected_height_per_second: Default::default(),
            header_sync_initial_timeout: Default::default(),
            header_sync_progress_timeout: Default::default(),
            header_sync_stall_ban_timeout: Default::default(),
            log_summary_period: Default::default(),
            log_summary_style: Default::default(),
            max_block_production_delay: Default::default(),
            max_block_wait_delay: Default::default(),
            max_gas_burnt_view: Default::default(),
            min_block_production_delay: Default::default(),
            min_num_peers: Default::default(),
            num_block_producer_seats: Default::default(),
            orphan_state_witness_max_size: Default::default(),
            orphan_state_witness_pool_size: Default::default(),
            produce_chunk_add_transactions_time_limit: Default::default(),
            produce_empty_blocks: Default::default(),
            protocol_version_check: Default::default(),
            receipt_to_tx_max_hint_window: Default::default(),
            receipt_to_tx_max_hop_distance: Default::default(),
            receipt_to_tx_max_outcomes_per_request: Default::default(),
            resharding_config: Default::default(),
            rpc_addr: Default::default(),
            save_invalid_witnesses: Default::default(),
            save_latest_witnesses: Default::default(),
            save_receipt_to_tx: Default::default(),
            save_state_changes: Default::default(),
            save_trie_changes: Default::default(),
            save_tx_outcomes: Default::default(),
            save_untracked_partial_chunks_parts: Default::default(),
            skip_sync_wait: Default::default(),
            state_request_server_threads: Default::default(),
            state_request_throttle_period: Default::default(),
            state_requests_per_throttle_period: Default::default(),
            state_sync: Default::default(),
            state_sync_p2p_timeout: Default::default(),
            state_sync_retry_backoff: Default::default(),
            sync_check_period: Default::default(),
            sync_height_threshold: Default::default(),
            sync_max_block_requests: Default::default(),
            sync_step_period: Default::default(),
            tracked_shards_config: Default::default(),
            transaction_pool_size_limit: Default::default(),
            transaction_pool_strict_nonce_ttl_blocks: Default::default(),
            transaction_request_handler_threads: Default::default(),
            trie_viewer_state_size_limit: Default::default(),
            tx_routing_height_horizon: Default::default(),
            version: Default::default(),
            view_access_keys_limit: Default::default(),
            view_client_threads: Default::default(),
        }
    }
}
///`RpcCongestionLevelRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcCongestionLevelRequest {
    BlockShardId { block_id: BlockId, shard_id: ShardId },
    ChunkHash { chunk_id: CryptoHash },
}
///`RpcCongestionLevelResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcCongestionLevelResponse {
    pub congestion_level: f64,
}
///`RpcGasPriceRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcGasPriceRequest {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_id: ::std::option::Option<BlockId>,
}
impl ::std::default::Default for RpcGasPriceRequest {
    fn default() -> Self {
        Self {
            block_id: Default::default(),
        }
    }
}
///`RpcGasPriceResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcGasPriceResponse {
    pub gas_price: NearToken,
}
///`RpcHealthRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RpcHealthRequest(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for RpcHealthRequest {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<RpcHealthRequest>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: RpcHealthRequest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for RpcHealthRequest {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`RpcHealthResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RpcHealthResponse(pub ());
impl ::std::ops::Deref for RpcHealthResponse {
    type Target = ();
    fn deref(&self) -> &() {
        &self.0
    }
}
impl ::std::convert::From<RpcHealthResponse> for () {
    fn from(value: RpcHealthResponse) -> Self {
        value.0
    }
}
impl ::std::convert::From<()> for RpcHealthResponse {
    fn from(value: ()) -> Self {
        Self(value)
    }
}
///`RpcIndexerBlockRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RpcIndexerBlockRequest {
    pub block_hash: CryptoHash,
}
///Resulting struct represents block with chunks
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcIndexerBlockResponse {
    pub block: BlockView,
    pub shards: ::std::vec::Vec<IndexerShard>,
    /**The node's configured chunk and execution coverage, in block layout order.
Carried chunks remain None inside the message even for tracked shards.*/
    pub tracked_shards: ::std::vec::Vec<ShardId>,
}
///`RpcKnownProducer`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcKnownProducer {
    pub account_id: AccountId,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub addr: ::std::option::Option<::std::string::String>,
    pub peer_id: PeerId,
}
///`RpcLightClientBlockProofRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcLightClientBlockProofRequest {
    pub block_hash: CryptoHash,
    pub light_client_head: CryptoHash,
}
///`RpcLightClientBlockProofResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcLightClientBlockProofResponse {
    pub block_header_lite: LightClientBlockLiteView,
    pub block_proof: ::std::vec::Vec<MerklePathItem>,
}
///`RpcLightClientExecutionProofRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum RpcLightClientExecutionProofRequest {
    ///Transaction
    #[serde(rename = "transaction")]
    Transaction {
        light_client_head: CryptoHash,
        sender_id: AccountId,
        transaction_hash: CryptoHash,
    },
    ///Receipt
    #[serde(rename = "receipt")]
    Receipt {
        light_client_head: CryptoHash,
        receipt_id: CryptoHash,
        receiver_id: AccountId,
    },
}
///`RpcLightClientExecutionProofResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcLightClientExecutionProofResponse {
    pub block_header_lite: LightClientBlockLiteView,
    pub block_proof: ::std::vec::Vec<MerklePathItem>,
    pub outcome_proof: ExecutionOutcomeWithIdView,
    pub outcome_root_proof: ::std::vec::Vec<MerklePathItem>,
}
///`RpcLightClientNextBlockRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcLightClientNextBlockRequest {
    pub last_block_hash: CryptoHash,
}
///A state for the current head of a light client. More info [here](https://nomicon.io/ChainSpec/LightClient).
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcLightClientNextBlockResponse {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub approvals_after_next: ::std::vec::Vec<::std::option::Option<Signature>>,
    /**Inner part of the block header that gets hashed, split into two parts, one that is sent
   to light clients, and the rest*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub inner_lite: ::std::option::Option<BlockHeaderInnerLiteView>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub inner_rest_hash: ::std::option::Option<CryptoHash>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub next_block_inner_hash: ::std::option::Option<CryptoHash>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub next_bps: ::std::option::Option<::std::vec::Vec<ValidatorStakeView>>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub prev_block_hash: ::std::option::Option<CryptoHash>,
}
impl ::std::default::Default for RpcLightClientNextBlockResponse {
    fn default() -> Self {
        Self {
            approvals_after_next: Default::default(),
            inner_lite: Default::default(),
            inner_rest_hash: Default::default(),
            next_block_inner_hash: Default::default(),
            next_bps: Default::default(),
            prev_block_hash: Default::default(),
        }
    }
}
///`RpcMaintenanceWindowsRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcMaintenanceWindowsRequest {
    pub account_id: AccountId,
}
///`RpcNetworkInfoRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RpcNetworkInfoRequest(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for RpcNetworkInfoRequest {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<RpcNetworkInfoRequest>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: RpcNetworkInfoRequest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for RpcNetworkInfoRequest {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`RpcNetworkInfoResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcNetworkInfoResponse {
    pub active_peers: ::std::vec::Vec<RpcPeerInfo>,
    ///Accounts of known block and chunk producers from routing table.
    pub known_producers: ::std::vec::Vec<RpcKnownProducer>,
    pub num_active_peers: u32,
    pub peer_max_count: u32,
    pub received_bytes_per_sec: u64,
    pub sent_bytes_per_sec: u64,
}
///`RpcPeerInfo`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcPeerInfo {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub account_id: ::std::option::Option<AccountId>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub addr: ::std::option::Option<::std::string::String>,
    pub id: PeerId,
}
///`RpcProtocolConfigRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RpcProtocolConfigRequest {
    #[serde(rename = "block_id")]
    BlockId(BlockId),
    #[serde(rename = "finality")]
    Finality(Finality),
    #[serde(rename = "sync_checkpoint")]
    SyncCheckpoint(SyncCheckpoint),
}
impl ::std::convert::From<BlockId> for RpcProtocolConfigRequest {
    fn from(value: BlockId) -> Self {
        Self::BlockId(value)
    }
}
impl ::std::convert::From<Finality> for RpcProtocolConfigRequest {
    fn from(value: Finality) -> Self {
        Self::Finality(value)
    }
}
impl ::std::convert::From<SyncCheckpoint> for RpcProtocolConfigRequest {
    fn from(value: SyncCheckpoint) -> Self {
        Self::SyncCheckpoint(value)
    }
}
///`RpcProtocolConfigResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcProtocolConfigResponse {
    ///Threshold for kicking out block producers, between 0 and 100.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_producer_kickout_threshold: ::std::option::Option<u8>,
    /**ID of the blockchain. This must be unique for every blockchain.
If your testnet blockchains do not have unique chain IDs, you will have a bad time.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chain_id: ::std::option::Option<::std::string::String>,
    ///Threshold for kicking out chunk producers, between 0 and 100.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_producer_kickout_threshold: ::std::option::Option<u8>,
    ///Threshold for kicking out nodes which are only chunk validators, between 0 and 100.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub chunk_validator_only_kickout_threshold: ::std::option::Option<u8>,
    ///Enable dynamic re-sharding.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub dynamic_resharding: ::std::option::Option<bool>,
    ///Epoch length counted in block heights.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub epoch_length: ::std::option::Option<u64>,
    ///Fishermen stake threshold.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub fishermen_threshold: ::std::option::Option<NearToken>,
    ///Initial gas limit.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub gas_limit: ::std::option::Option<NearGas>,
    ///Gas price adjustment rate
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub gas_price_adjustment_rate: ::std::option::Option<[i32; 2usize]>,
    ///Height of genesis block.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub genesis_height: ::std::option::Option<u64>,
    ///Official time of blockchain start.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub genesis_time: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
    ///Maximum gas price.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_gas_price: ::std::option::Option<NearToken>,
    ///Maximum inflation on the total supply every epoch.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_inflation_rate: ::std::option::Option<[i32; 2usize]>,
    ///Max stake percentage of the validators we will kick out.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub max_kickout_stake_perc: ::std::option::Option<u8>,
    ///Minimum gas price. It is also the initial gas price.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub min_gas_price: ::std::option::Option<NearToken>,
    ///The minimum stake required for staking is last seat price divided by this number.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub minimum_stake_divisor: ::std::option::Option<u64>,
    /**The lowest ratio s/s_total any block producer can have.
See <https://github.com/near/NEPs/pull/167> for details*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub minimum_stake_ratio: ::std::option::Option<[i32; 2usize]>,
    ///The minimum number of validators each shard must have
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub minimum_validators_per_shard: ::std::option::Option<u64>,
    ///Number of block producer seats at genesis.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_block_producer_seats: ::std::option::Option<u64>,
    ///Expected number of blocks per year
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_blocks_per_year: ::std::option::Option<u64>,
    ///Online maximum threshold above which validator gets full reward.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub online_max_threshold: ::std::option::Option<[i32; 2usize]>,
    ///Online minimum threshold below which validator doesn't receive reward.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub online_min_threshold: ::std::option::Option<[i32; 2usize]>,
    ///Protocol treasury rate
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub protocol_reward_rate: ::std::option::Option<[i32; 2usize]>,
    ///Protocol treasury account
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub protocol_treasury_account: ::std::option::Option<AccountId>,
    ///Threshold of stake that needs to indicate that they ready for upgrade.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub protocol_upgrade_stake_threshold: ::std::option::Option<[i32; 2usize]>,
    ///Current Protocol Version
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub protocol_version: ::std::option::Option<u32>,
    ///Runtime configuration (mostly economics constants).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub runtime_config: ::std::option::Option<RuntimeConfigView>,
    ///Layout information regarding how to split accounts to shards
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shard_layout: ::std::option::Option<ShardLayout>,
    /**If true, shuffle the chunk producers across shards. In other words, if
the shard assignments were `[S_0, S_1, S_2, S_3]` where `S_i` represents
the set of chunk producers for shard `i`, if this flag were true, the
shard assignments might become, for example, `[S_2, S_0, S_3, S_1]`.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shuffle_shard_assignment_for_chunk_producers: ::std::option::Option<bool>,
    ///Number of target chunk validator mandates for each shard.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub target_validator_mandates_per_shard: ::std::option::Option<u64>,
    ///Number of blocks for which a given transaction is valid
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub transaction_validity_period: ::std::option::Option<u64>,
}
impl ::std::default::Default for RpcProtocolConfigResponse {
    fn default() -> Self {
        Self {
            block_producer_kickout_threshold: Default::default(),
            chain_id: Default::default(),
            chunk_producer_kickout_threshold: Default::default(),
            chunk_validator_only_kickout_threshold: Default::default(),
            dynamic_resharding: Default::default(),
            epoch_length: Default::default(),
            fishermen_threshold: Default::default(),
            gas_limit: Default::default(),
            gas_price_adjustment_rate: Default::default(),
            genesis_height: Default::default(),
            genesis_time: Default::default(),
            max_gas_price: Default::default(),
            max_inflation_rate: Default::default(),
            max_kickout_stake_perc: Default::default(),
            min_gas_price: Default::default(),
            minimum_stake_divisor: Default::default(),
            minimum_stake_ratio: Default::default(),
            minimum_validators_per_shard: Default::default(),
            num_block_producer_seats: Default::default(),
            num_blocks_per_year: Default::default(),
            online_max_threshold: Default::default(),
            online_min_threshold: Default::default(),
            protocol_reward_rate: Default::default(),
            protocol_treasury_account: Default::default(),
            protocol_upgrade_stake_threshold: Default::default(),
            protocol_version: Default::default(),
            runtime_config: Default::default(),
            shard_layout: Default::default(),
            shuffle_shard_assignment_for_chunk_producers: Default::default(),
            target_validator_mandates_per_shard: Default::default(),
            transaction_validity_period: Default::default(),
        }
    }
}
///`RpcReceiptRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcReceiptRequest {
    pub receipt_id: CryptoHash,
}
///`RpcReceiptResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcReceiptResponse {
    pub predecessor_id: AccountId,
    ///Deprecated, retained for backward compatibility.
    #[serde(default)]
    pub priority: u64,
    pub receipt: ReceiptEnumView,
    pub receipt_id: CryptoHash,
    pub receiver_id: AccountId,
}
///`RpcReceiptToTxRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcReceiptToTxRequest {
    /**Block height near where receipt was created. Enables hint fallback
scan on column miss. Anchor refreshes to each scan-resolved parent's
exact execution height; later ancestors bounded via causality
(emit before execute), so subsequent column-miss scans go
`Ancestor`. Bump `receipt_to_tx_max_hop_distance` if cold archival
gaps exceed default 20.

Cold-storage cost: per-row latency orders of magnitude over hot. To
bound request cost:
  - Supply `block_height` within parent's `±window` (default 5).
  - Supply `shard_id`. Omit → all-shards enumeration until walker
    crosses `FromReceipt` hop, multiplying cold-read cost.
  - Don't widen `window` beyond indexer's accuracy; budget shared
    across full ancestry walk.

Receipt-id-only queries against periods with `save_receipt_to_tx`
disabled stay unsupported: column never written, no self-locating.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_height: ::std::option::Option<u64>,
    pub receipt_id: CryptoHash,
    /**Shard hint. Narrows scan to this shard at hint height. Omit to
enumerate all tracked shards (higher cost). After walker crosses a
receipt-origin hop, shard derived from parent's predecessor account
and hint no longer applies. Best-effort across resharding: layout
shifts can miss producer, walk returns `UnknownReceipt`.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shard_id: ::std::option::Option<ShardId>,
    /**Pre-first-scan width: `±window` heights around hint. Caps at
`receipt_to_tx_max_hint_window` (default 20). Ignored after first
scan-resolved hop — walker switches to `Ancestor` mode at
`receipt_to_tx_max_hop_distance` width.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub window: ::std::option::Option<u64>,
}
///`RpcReceiptToTxResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcReceiptToTxResponse {
    pub sender_account_id: AccountId,
    pub transaction_hash: CryptoHash,
}
/**On the wire, a signed transaction goes in `signed_tx_base64` and an ECC in
`external_call_base64`, so requests with a signed transaction look as they did before ECCs.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcSendTransactionRequest {
    ///An external contract call (ECC). Exactly one of this and `signed_tx_base64` is expected.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub external_call_base64: ::std::option::Option<EccTransaction>,
    ///A signed transaction. Exactly one of this and `external_call_base64` is expected.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub signed_tx_base64: ::std::option::Option<SignedTransaction>,
    #[serde(default = "defaults::rpc_send_transaction_request_wait_until")]
    pub wait_until: TxExecutionStatus,
}
impl ::std::default::Default for RpcSendTransactionRequest {
    fn default() -> Self {
        Self {
            external_call_base64: Default::default(),
            signed_tx_base64: Default::default(),
            wait_until: defaults::rpc_send_transaction_request_wait_until(),
        }
    }
}
///`RpcSplitStorageInfoRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RpcSplitStorageInfoRequest(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for RpcSplitStorageInfoRequest {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<RpcSplitStorageInfoRequest>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: RpcSplitStorageInfoRequest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for RpcSplitStorageInfoRequest {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///Contains the split storage information.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcSplitStorageInfoResponse {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub cold_head_height: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub final_head_height: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub head_height: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub hot_db_kind: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for RpcSplitStorageInfoResponse {
    fn default() -> Self {
        Self {
            cold_head_height: Default::default(),
            final_head_height: Default::default(),
            head_height: Default::default(),
            hot_db_kind: Default::default(),
        }
    }
}
/**It is a [serializable view] of [`StateChangesRequest`].

[serializable view]: ./index.html
[`StateChangesRequest`]: ../types/struct.StateChangesRequest.html*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcStateChangesInBlockByTypeRequest {
    Variant0(RpcStateChangesInBlockByTypeRequestVariant0),
    Variant1(RpcStateChangesInBlockByTypeRequestVariant1),
    Variant2(RpcStateChangesInBlockByTypeRequestVariant2),
}
impl ::std::convert::From<RpcStateChangesInBlockByTypeRequestVariant0>
for RpcStateChangesInBlockByTypeRequest {
    fn from(value: RpcStateChangesInBlockByTypeRequestVariant0) -> Self {
        Self::Variant0(value)
    }
}
impl ::std::convert::From<RpcStateChangesInBlockByTypeRequestVariant1>
for RpcStateChangesInBlockByTypeRequest {
    fn from(value: RpcStateChangesInBlockByTypeRequestVariant1) -> Self {
        Self::Variant1(value)
    }
}
impl ::std::convert::From<RpcStateChangesInBlockByTypeRequestVariant2>
for RpcStateChangesInBlockByTypeRequest {
    fn from(value: RpcStateChangesInBlockByTypeRequestVariant2) -> Self {
        Self::Variant2(value)
    }
}
///`RpcStateChangesInBlockByTypeRequestVariant0`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcStateChangesInBlockByTypeRequestVariant0 {
    Variant0 {
        account_ids: ::std::vec::Vec<AccountId>,
        block_id: BlockId,
        changes_type: ::std::string::String,
    },
    Variant1 {
        block_id: BlockId,
        changes_type: ::std::string::String,
        keys: ::std::vec::Vec<AccountWithPublicKey>,
    },
    Variant2 {
        account_ids: ::std::vec::Vec<AccountId>,
        block_id: BlockId,
        changes_type: ::std::string::String,
    },
    Variant3 {
        account_ids: ::std::vec::Vec<AccountId>,
        block_id: BlockId,
        changes_type: ::std::string::String,
    },
    Variant4 {
        account_ids: ::std::vec::Vec<AccountId>,
        block_id: BlockId,
        changes_type: ::std::string::String,
        key_prefix_base64: StoreKey,
    },
}
///`RpcStateChangesInBlockByTypeRequestVariant1`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcStateChangesInBlockByTypeRequestVariant1 {
    Variant0 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        finality: Finality,
    },
    Variant1 {
        changes_type: ::std::string::String,
        finality: Finality,
        keys: ::std::vec::Vec<AccountWithPublicKey>,
    },
    Variant2 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        finality: Finality,
    },
    Variant3 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        finality: Finality,
    },
    Variant4 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        finality: Finality,
        key_prefix_base64: StoreKey,
    },
}
///`RpcStateChangesInBlockByTypeRequestVariant2`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcStateChangesInBlockByTypeRequestVariant2 {
    Variant0 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        sync_checkpoint: SyncCheckpoint,
    },
    Variant1 {
        changes_type: ::std::string::String,
        keys: ::std::vec::Vec<AccountWithPublicKey>,
        sync_checkpoint: SyncCheckpoint,
    },
    Variant2 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        sync_checkpoint: SyncCheckpoint,
    },
    Variant3 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        sync_checkpoint: SyncCheckpoint,
    },
    Variant4 {
        account_ids: ::std::vec::Vec<AccountId>,
        changes_type: ::std::string::String,
        key_prefix_base64: StoreKey,
        sync_checkpoint: SyncCheckpoint,
    },
}
///`RpcStateChangesInBlockByTypeResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcStateChangesInBlockByTypeResponse {
    pub block_hash: CryptoHash,
    pub changes: ::std::vec::Vec<StateChangeKindView>,
}
///`RpcStateChangesInBlockRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RpcStateChangesInBlockRequest {
    #[serde(rename = "block_id")]
    BlockId(BlockId),
    #[serde(rename = "finality")]
    Finality(Finality),
    #[serde(rename = "sync_checkpoint")]
    SyncCheckpoint(SyncCheckpoint),
}
impl ::std::convert::From<BlockId> for RpcStateChangesInBlockRequest {
    fn from(value: BlockId) -> Self {
        Self::BlockId(value)
    }
}
impl ::std::convert::From<Finality> for RpcStateChangesInBlockRequest {
    fn from(value: Finality) -> Self {
        Self::Finality(value)
    }
}
impl ::std::convert::From<SyncCheckpoint> for RpcStateChangesInBlockRequest {
    fn from(value: SyncCheckpoint) -> Self {
        Self::SyncCheckpoint(value)
    }
}
///`RpcStateChangesInBlockResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcStateChangesInBlockResponse {
    pub block_hash: CryptoHash,
    pub changes: ::std::vec::Vec<StateChangeWithCauseView>,
}
///`RpcStatusRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RpcStatusRequest(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for RpcStatusRequest {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<RpcStatusRequest>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: RpcStatusRequest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for RpcStatusRequest {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`RpcStatusResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcStatusResponse {
    ///Unique chain id.
    pub chain_id: ::std::string::String,
    ///Information about last blocks, network, epoch and chain & chunk info.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub detailed_debug_status: ::std::option::Option<DetailedDebugStatus>,
    ///Genesis hash of the chain.
    pub genesis_hash: CryptoHash,
    ///Latest protocol version that this client supports.
    pub latest_protocol_version: u32,
    ///Deprecated; same as `validator_public_key` which you should use instead.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub node_key: ::std::option::Option<PublicKey>,
    ///Public key of the node.
    pub node_public_key: PublicKey,
    ///Currently active protocol version.
    pub protocol_version: u32,
    ///Address for RPC server.  None if node doesn't have RPC endpoint enabled.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub rpc_addr: ::std::option::Option<::std::string::String>,
    ///Sync status of the node.
    pub sync_info: StatusSyncInfo,
    ///Uptime of the node.
    pub uptime_sec: i64,
    ///Validator id of the node
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub validator_account_id: ::std::option::Option<AccountId>,
    ///Public key of the validator.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub validator_public_key: ::std::option::Option<PublicKey>,
    ///Current epoch validators.
    pub validators: ::std::vec::Vec<ValidatorInfo>,
    ///Binary version.
    pub version: Version,
}
///`RpcTransactionResponse`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcTransactionResponse {
    FinalExecutionOutcomeWithReceiptView {
        final_execution_status: TxExecutionStatus,
        ///Receipts generated from the transaction
        receipts: ::std::vec::Vec<ReceiptView>,
        ///The execution outcome of receipts.
        receipts_outcome: ::std::vec::Vec<ExecutionOutcomeWithIdView>,
        /**Execution status defined by chain.rs:get_final_transaction_result
FinalExecutionStatus::NotStarted - the tx is not converted to the receipt yet
FinalExecutionStatus::Started - we have at least 1 receipt, but the first leaf receipt_id (using dfs) hasn't finished the execution
FinalExecutionStatus::Failure - the result of the first leaf receipt_id
FinalExecutionStatus::SuccessValue - the result of the first leaf receipt_id*/
        status: FinalExecutionStatus,
        ///The transaction, signed or an external call.
        transaction: TransactionEnvelopeView,
        ///The execution outcome of the transaction.
        transaction_outcome: ExecutionOutcomeWithIdView,
    },
    FinalExecutionOutcomeView {
        final_execution_status: TxExecutionStatus,
        ///The execution outcome of receipts.
        receipts_outcome: ::std::vec::Vec<ExecutionOutcomeWithIdView>,
        /**Execution status defined by chain.rs:get_final_transaction_result
FinalExecutionStatus::NotStarted - the tx is not converted to the receipt yet
FinalExecutionStatus::Started - we have at least 1 receipt, but the first leaf receipt_id (using dfs) hasn't finished the execution
FinalExecutionStatus::Failure - the result of the first leaf receipt_id
FinalExecutionStatus::SuccessValue - the result of the first leaf receipt_id*/
        status: FinalExecutionStatus,
        ///The transaction, signed or an external call.
        transaction: TransactionEnvelopeView,
        ///The execution outcome of the transaction.
        transaction_outcome: ExecutionOutcomeWithIdView,
    },
    Empty { final_execution_status: TxExecutionStatus },
}
///`RpcTransactionStatusRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcTransactionStatusRequest {
    SignedTxBase64 {
        signed_tx_base64: SignedTransaction,
        #[serde(
            default = "defaults::rpc_transaction_status_request_signed_tx_base64_wait_until"
        )]
        wait_until: TxExecutionStatus,
    },
    TxHashSenderAccountId {
        sender_account_id: AccountId,
        tx_hash: CryptoHash,
        #[serde(
            default = "defaults::rpc_transaction_status_request_tx_hash_sender_account_id_wait_until"
        )]
        wait_until: TxExecutionStatus,
    },
}
///`RpcValidatorRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RpcValidatorRequest {
    #[serde(rename = "epoch_id")]
    EpochId(EpochId),
    #[serde(rename = "block_id")]
    BlockId(BlockId),
    #[serde(rename = "latest")]
    Latest,
}
impl ::std::convert::From<EpochId> for RpcValidatorRequest {
    fn from(value: EpochId) -> Self {
        Self::EpochId(value)
    }
}
impl ::std::convert::From<BlockId> for RpcValidatorRequest {
    fn from(value: BlockId) -> Self {
        Self::BlockId(value)
    }
}
///Information about this epoch validators and next epoch validators
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcValidatorResponse {
    ///Fishermen for the current epoch
    pub current_fishermen: ::std::vec::Vec<ValidatorStakeView>,
    ///Proposals in the current epoch
    pub current_proposals: ::std::vec::Vec<ValidatorStakeView>,
    ///Validators for the current epoch
    pub current_validators: ::std::vec::Vec<CurrentEpochValidatorInfo>,
    ///Epoch height
    pub epoch_height: u64,
    ///Epoch start block height
    pub epoch_start_height: u64,
    ///Fishermen for the next epoch
    pub next_fishermen: ::std::vec::Vec<ValidatorStakeView>,
    ///Validators for the next epoch
    pub next_validators: ::std::vec::Vec<NextEpochValidatorInfo>,
    ///Kickout in the previous epoch
    pub prev_epoch_kickout: ::std::vec::Vec<ValidatorKickoutView>,
    /**Per-validator rewards paid out at the start of the previous epoch.
For epoch E, this contains the rewards earned in epoch E-2 that were
added to validator and treasury balances at the first block of epoch
E-1 (via `ValidatorAccountsUpdate`).*/
    #[serde(default, skip_serializing_if = ":: std :: collections :: HashMap::is_empty")]
    pub validator_reward_paid_prev_epoch: ::std::collections::HashMap<
        ::std::string::String,
        NearToken,
    >,
}
///`RpcValidatorsOrderedRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcValidatorsOrderedRequest {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub block_id: ::std::option::Option<BlockId>,
}
impl ::std::default::Default for RpcValidatorsOrderedRequest {
    fn default() -> Self {
        Self {
            block_id: Default::default(),
        }
    }
}
///`RpcViewAccessKeyListRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcViewAccessKeyListRequest {
    BlockIdAccountId {
        account_id: AccountId,
        /**Pagination cursor: resume the listing strictly after this access key.
Pass the `last_key` returned by the previous page.*/
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        after_key: ::std::option::Option<PublicKeyHandle>,
        block_id: BlockId,
        ///Maximum number of access keys to return in this page.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        limit: ::std::option::Option<::std::num::NonZeroU32>,
    },
    FinalityAccountId {
        account_id: AccountId,
        /**Pagination cursor: resume the listing strictly after this access key.
Pass the `last_key` returned by the previous page.*/
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        after_key: ::std::option::Option<PublicKeyHandle>,
        finality: Finality,
        ///Maximum number of access keys to return in this page.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        limit: ::std::option::Option<::std::num::NonZeroU32>,
    },
    SyncCheckpointAccountId {
        account_id: AccountId,
        /**Pagination cursor: resume the listing strictly after this access key.
Pass the `last_key` returned by the previous page.*/
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        after_key: ::std::option::Option<PublicKeyHandle>,
        ///Maximum number of access keys to return in this page.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        limit: ::std::option::Option<::std::num::NonZeroU32>,
        sync_checkpoint: SyncCheckpoint,
    },
}
///Lists access keys
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcViewAccessKeyListResponse {
    pub block_hash: CryptoHash,
    pub block_height: u64,
    pub keys: ::std::vec::Vec<AccessKeyInfoView>,
    /**Pagination cursor. When `Some`, the listing was truncated and the caller
should issue another request with `after_key` set to this handle to fetch
the next page. `None` means this was the last page.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_key: ::std::option::Option<PublicKeyHandle>,
}
///`RpcViewAccessKeyRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcViewAccessKeyRequest {
    BlockIdAccountId { account_id: AccountId, block_id: BlockId, public_key: PublicKey },
    FinalityAccountId {
        account_id: AccountId,
        finality: Finality,
        public_key: PublicKey,
    },
    SyncCheckpointAccountId {
        account_id: AccountId,
        public_key: PublicKey,
        sync_checkpoint: SyncCheckpoint,
    },
}
///Describes access key permission scope and nonce.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcViewAccessKeyResponse {
    pub block_hash: CryptoHash,
    pub block_height: u64,
    ///Current nonce; each transaction signed with this key must use a strictly greater value.
    pub nonce: u64,
    ///Access scope: full access, or a function-call permission with an optional allowance and method/receiver limits.
    pub permission: AccessKeyPermissionView,
}
///`RpcViewAccountRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcViewAccountRequest {
    BlockIdAccountId { account_id: AccountId, block_id: BlockId },
    FinalityAccountId { account_id: AccountId, finality: Finality },
    SyncCheckpointAccountId { account_id: AccountId, sync_checkpoint: SyncCheckpoint },
}
///A view of the account
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcViewAccountResponse {
    ///Liquid (non-staked) account balance, in yoctoNEAR.
    pub amount: NearToken,
    pub block_hash: CryptoHash,
    pub block_height: u64,
    /**The account's current bootstrap nonce, present only while it is
uninitialized. A self-signed state init, the one transaction such an
account can send, must use exactly `bootstrap_nonce + 1`. This is the
only way for a client to learn it: there is no access key to query.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bootstrap_nonce: ::std::option::Option<u64>,
    ///Hash of the deployed contract code; the all-`1`s hash when no contract is deployed.
    pub code_hash: CryptoHash,
    ///Set when the account uses a global contract referenced by the deploying account id.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub global_contract_account_id: ::std::option::Option<AccountId>,
    ///Set when the account uses a global contract referenced by code hash.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub global_contract_hash: ::std::option::Option<CryptoHash>,
    ///Staked balance locked for validation, in yoctoNEAR.
    pub locked: NearToken,
    /**Whether the account is initialized. Only a universal account can be
uninitialized: it has no access keys, code or data until a
`UniversalStateInit` arrives. Omitted for initialized accounts.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<AccountState>,
    ///Deprecated and unused. TODO(2271): remove.
    #[serde(default)]
    pub storage_paid_at: u64,
    ///Total storage used by the account, in bytes.
    pub storage_usage: u64,
}
///`RpcViewCodeRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcViewCodeRequest {
    BlockIdAccountId { account_id: AccountId, block_id: BlockId },
    FinalityAccountId { account_id: AccountId, finality: Finality },
    SyncCheckpointAccountId { account_id: AccountId, sync_checkpoint: SyncCheckpoint },
}
///A view of the contract code.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcViewCodeResponse {
    pub block_hash: CryptoHash,
    pub block_height: u64,
    pub code_base64: ::std::string::String,
    pub hash: CryptoHash,
}
///`RpcViewStateRequest`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RpcViewStateRequest {
    BlockIdAccountId {
        account_id: AccountId,
        ///Resume listing after this key (exclusive); must start with `prefix`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        after_key_base64: ::std::option::Option<StoreKey>,
        block_id: BlockId,
        #[serde(default)]
        include_proof: bool,
        ///Maximum number of entries to return in this page.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        limit: ::std::option::Option<::std::num::NonZeroU32>,
        prefix_base64: StoreKey,
    },
    FinalityAccountId {
        account_id: AccountId,
        ///Resume listing after this key (exclusive); must start with `prefix`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        after_key_base64: ::std::option::Option<StoreKey>,
        finality: Finality,
        #[serde(default)]
        include_proof: bool,
        ///Maximum number of entries to return in this page.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        limit: ::std::option::Option<::std::num::NonZeroU32>,
        prefix_base64: StoreKey,
    },
    SyncCheckpointAccountId {
        account_id: AccountId,
        ///Resume listing after this key (exclusive); must start with `prefix`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        after_key_base64: ::std::option::Option<StoreKey>,
        #[serde(default)]
        include_proof: bool,
        ///Maximum number of entries to return in this page.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        limit: ::std::option::Option<::std::num::NonZeroU32>,
        prefix_base64: StoreKey,
        sync_checkpoint: SyncCheckpoint,
    },
}
///Resulting state values for a view state query request
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RpcViewStateResponse {
    pub block_hash: CryptoHash,
    pub block_height: u64,
    ///Cursor to resume from: present when more entries remain, absent when the listing is complete.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub last_key: ::std::option::Option<StoreKey>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub proof: ::std::vec::Vec<::std::string::String>,
    pub values: ::std::vec::Vec<StateItem>,
}
///View that preserves JSON format of the runtime config.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RuntimeConfigView {
    /**How much creating an account should cost in NEAR. Taken into account when burning gas for
account creation.*/
    #[serde(default = "defaults::runtime_config_view_account_creation_charge")]
    pub account_creation_charge: NearToken,
    ///Config that defines rules for account creation.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub account_creation_config: ::std::option::Option<AccountCreationConfigView>,
    ///The configuration for congestion control.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub congestion_control_config: ::std::option::Option<CongestionControlConfigView>,
    ///Limits on external contract calls, per call and per chunk.
    #[serde(default = "defaults::runtime_config_view_external_calls_config")]
    pub external_calls_config: ExternalCallsConfigView,
    /**Minimum price at which the gas attached to a receipt is purchased. The price at which it is
burned might be lower, in which case the difference is refunded after execution.*/
    #[serde(default = "defaults::runtime_config_view_min_gas_purchase_price")]
    pub min_gas_purchase_price: NearToken,
    /**Amount of yN per byte required to have on the account.  See
<https://nomicon.io/Economics/Economics.html#state-stake> for details.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_amount_per_byte: ::std::option::Option<NearToken>,
    /**Costs of different actions that need to be performed when sending and
processing transaction and receipts.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub transaction_costs: ::std::option::Option<RuntimeFeesConfigView>,
    ///Config of wasm operations.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub wasm_config: ::std::option::Option<VmConfigView>,
    ///Configuration specific to ChunkStateWitness.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub witness_config: ::std::option::Option<WitnessConfigView>,
}
impl ::std::default::Default for RuntimeConfigView {
    fn default() -> Self {
        Self {
            account_creation_charge: defaults::runtime_config_view_account_creation_charge(),
            account_creation_config: Default::default(),
            congestion_control_config: Default::default(),
            external_calls_config: defaults::runtime_config_view_external_calls_config(),
            min_gas_purchase_price: defaults::runtime_config_view_min_gas_purchase_price(),
            storage_amount_per_byte: Default::default(),
            transaction_costs: Default::default(),
            wasm_config: Default::default(),
            witness_config: Default::default(),
        }
    }
}
///Describes different fees for the runtime
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RuntimeFeesConfigView {
    ///Describes the cost of creating a certain action, `Action`. Includes all variants.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub action_creation_config: ::std::option::Option<ActionCreationConfigView>,
    /**Describes the cost of creating an action receipt, `ActionReceipt`, excluding the actual cost
of actions.
- `send` cost is burned when a receipt is created using `promise_create` or
    `promise_batch_create`
- `exec` cost is burned when the receipt is being executed.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub action_receipt_creation_config: ::std::option::Option<Fee>,
    ///Fraction of the burnt gas to reward to the contract account for execution.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub burnt_gas_reward: ::std::option::Option<[i32; 2usize]>,
    ///Describes the cost of creating a data receipt, `DataReceipt`.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub data_receipt_creation_config: ::std::option::Option<
        DataReceiptCreationConfigView,
    >,
    /**Describes the extra cost of verifying an ML-DSA-65 signature above the
cost of verifying the standard signature types.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ml_dsa_65_verification_cost: ::std::option::Option<NearGas>,
    ///Pessimistic gas price inflation ratio.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub pessimistic_gas_price_inflation_ratio: ::std::option::Option<[i32; 2usize]>,
    ///Describes fees for storage.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub storage_usage_config: ::std::option::Option<StorageUsageConfigView>,
}
impl ::std::default::Default for RuntimeFeesConfigView {
    fn default() -> Self {
        Self {
            action_creation_config: Default::default(),
            action_receipt_creation_config: Default::default(),
            burnt_gas_reward: Default::default(),
            data_receipt_creation_config: Default::default(),
            ml_dsa_65_verification_cost: Default::default(),
            pessimistic_gas_price_inflation_ratio: Default::default(),
            storage_usage_config: Default::default(),
        }
    }
}
/**The shard identifier. It may be an arbitrary number - it does not need to be
a number in the range 0..NUM_SHARDS. The shard ids do not need to be
sequential or contiguous.

The shard id is wrapped in a new type to prevent the old pattern of using
indices in range 0..NUM_SHARDS and casting to ShardId. Once the transition
if fully complete it potentially may be simplified to a regular type alias.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ShardId(pub u64);
impl ::std::ops::Deref for ShardId {
    type Target = u64;
    fn deref(&self) -> &u64 {
        &self.0
    }
}
impl ::std::convert::From<ShardId> for u64 {
    fn from(value: ShardId) -> Self {
        value.0
    }
}
impl ::std::convert::From<u64> for ShardId {
    fn from(value: u64) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for ShardId {
    type Err = <u64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
impl ::std::convert::TryFrom<&str> for ShardId {
    type Error = <u64 as ::std::str::FromStr>::Err;
    fn try_from(value: &str) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<String> for ShardId {
    type Error = <u64 as ::std::str::FromStr>::Err;
    fn try_from(value: String) -> ::std::result::Result<Self, Self::Error> {
        value.parse()
    }
}
impl ::std::fmt::Display for ShardId {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
/**A versioned struct that contains all information needed to assign accounts to shards.

Because of re-sharding, the chain may use different shard layout to split shards at different
times. Currently, `ShardLayout` is stored as part of `EpochConfig`, which is generated each
epoch given the epoch protocol version. In mainnet/testnet, we use two shard layouts since
re-sharding has only happened once. It is stored as part of genesis config, see
default_simple_nightshade_shard_layout() Below is an overview for some important
functionalities of ShardLayout interface.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ShardLayout {
    V0(ShardLayoutV0),
    V1(ShardLayoutV1),
    V2(ShardLayoutV2),
    V3(ShardLayoutV3),
}
impl ::std::convert::From<ShardLayoutV0> for ShardLayout {
    fn from(value: ShardLayoutV0) -> Self {
        Self::V0(value)
    }
}
impl ::std::convert::From<ShardLayoutV1> for ShardLayout {
    fn from(value: ShardLayoutV1) -> Self {
        Self::V1(value)
    }
}
impl ::std::convert::From<ShardLayoutV2> for ShardLayout {
    fn from(value: ShardLayoutV2) -> Self {
        Self::V2(value)
    }
}
impl ::std::convert::From<ShardLayoutV3> for ShardLayout {
    fn from(value: ShardLayoutV3) -> Self {
        Self::V3(value)
    }
}
/**A shard layout that maps accounts evenly across all shards -- by calculate the hash of account
id and mod number of shards. This is added to capture the old `account_id_to_shard_id` algorithm,
to keep backward compatibility for some existing tests.
`parent_shards` for `ShardLayoutV1` is always `None`, meaning it can only be the first shard layout
a chain uses.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ShardLayoutV0 {
    ///Map accounts evenly across all shards
    pub num_shards: u64,
    ///Version of the shard layout, this is useful for uniquely identify the shard layout
    pub version: u32,
}
///`ShardLayoutV1`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ShardLayoutV1 {
    /**The boundary accounts are the accounts on boundaries between shards.
Each shard contains a range of accounts from one boundary account to
another - or the smallest or largest account possible. The total
number of shards is equal to the number of boundary accounts plus 1.*/
    pub boundary_accounts: ::std::vec::Vec<AccountId>,
    /**Maps shards from the last shard layout to shards that it splits to in this shard layout,
Useful for constructing states for the shards.
None for the genesis shard layout*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_split_map: ::std::option::Option<
        ::std::vec::Vec<::std::vec::Vec<ShardId>>,
    >,
    /**Maps shard in this shard layout to their parent shard
Since shard_ids always range from 0 to num_shards - 1, we use vec instead of a hashmap*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub to_parent_shard_map: ::std::option::Option<::std::vec::Vec<ShardId>>,
    ///Version of the shard layout, this is useful for uniquely identify the shard layout
    pub version: u32,
}
/**Counterpart to `ShardLayoutV2` composed of maps with string keys to aid
serde serialization.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ShardLayoutV2 {
    pub boundary_accounts: ::std::vec::Vec<AccountId>,
    pub id_to_index_map: ::std::collections::HashMap<::std::string::String, u32>,
    pub index_to_id_map: ::std::collections::HashMap<::std::string::String, ShardId>,
    pub shard_ids: ::std::vec::Vec<ShardId>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_parent_map: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ShardId>,
    >,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub shards_split_map: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::vec::Vec<ShardId>>,
    >,
    pub version: u32,
}
/**Counterpart to `ShardLayoutV3` composed of maps with string keys to aid
serde serialization.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ShardLayoutV3 {
    pub boundary_accounts: ::std::vec::Vec<AccountId>,
    pub id_to_index_map: ::std::collections::HashMap<::std::string::String, u32>,
    pub last_split: ShardId,
    pub shard_ids: ::std::vec::Vec<ShardId>,
    pub shards_split_map: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<ShardId>,
    >,
}
/**`ShardUId` is a unique representation for shards from different shard layouts.

Comparing to `ShardId`, which is just an ordinal number ranging from 0 to NUM_SHARDS-1,
`ShardUId` provides a way to unique identify shards when shard layouts may change across epochs.
This is important because we store states indexed by shards in our database, so we need a
way to unique identify shard even when shards change across epochs.
Another difference between `ShardUId` and `ShardId` is that `ShardUId` should only exist in
a node's internal state while `ShardId` can be exposed to outside APIs and used in protocol
level information (for example, `ShardChunkHeader` contains `ShardId` instead of `ShardUId`)*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ShardUId {
    pub shard_id: u32,
    pub version: u32,
}
///`Signature`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct Signature(pub ::std::string::String);
impl ::std::ops::Deref for Signature {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Signature> for ::std::string::String {
    fn from(value: Signature) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Signature {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for Signature {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for Signature {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`SignedDelegateAction`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SignedDelegateAction {
    pub delegate_action: DelegateAction,
    pub signature: Signature,
}
///`SignedTransaction`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct SignedTransaction(pub ::std::string::String);
impl ::std::ops::Deref for SignedTransaction {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SignedTransaction> for ::std::string::String {
    fn from(value: SignedTransaction) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for SignedTransaction {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for SignedTransaction {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for SignedTransaction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`SignedTransactionView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SignedTransactionView {
    pub actions: ::std::vec::Vec<ActionView>,
    pub hash: CryptoHash,
    pub nonce: u64,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub nonce_index: ::std::option::Option<u16>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub nonce_mode: ::std::option::Option<NonceMode>,
    ///Deprecated, retained for backward compatibility.
    #[serde(default)]
    pub priority_fee: u64,
    pub public_key: PublicKey,
    pub receiver_id: AccountId,
    pub signature: Signature,
    pub signer_id: AccountId,
}
///`SlashedValidator`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SlashedValidator {
    pub account_id: AccountId,
    pub is_double_sign: bool,
}
/**Per-validator chunk endorsement stats accumulated over a spice epoch,
indexed by the current epoch's validator id. Carried on the last block of
the epoch (see `BlockHeaderInnerRestV8`) and consumed by reward and kickout.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SpiceChunkEndorsementStats {
    pub expected: u32,
    pub produced: u32,
}
///An action which stakes signer_id tokens and setup's validator public key
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StakeAction {
    ///Validator key which will be used to sign transactions on behalf of signer_id
    pub public_key: PublicKey,
    ///Amount of tokens to stake.
    pub stake: NearToken,
}
///See crate::types::StateChangeCause for details.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum StateChangeCauseView {
    #[serde(rename = "not_writable_to_disk")]
    NotWritableToDisk,
    #[serde(rename = "initial_state")]
    InitialState,
    ///TransactionProcessing
    #[serde(rename = "transaction_processing")]
    TransactionProcessing { tx_hash: CryptoHash },
    ///ActionReceiptProcessingStarted
    #[serde(rename = "action_receipt_processing_started")]
    ActionReceiptProcessingStarted { receipt_hash: CryptoHash },
    ///ActionReceiptGasReward
    #[serde(rename = "action_receipt_gas_reward")]
    ActionReceiptGasReward { receipt_hash: CryptoHash },
    ///ReceiptProcessing
    #[serde(rename = "receipt_processing")]
    ReceiptProcessing { receipt_hash: CryptoHash },
    ///PostponedReceipt
    #[serde(rename = "postponed_receipt")]
    PostponedReceipt { receipt_hash: CryptoHash },
    #[serde(rename = "updated_delayed_receipts")]
    UpdatedDelayedReceipts,
    #[serde(rename = "validator_accounts_update")]
    ValidatorAccountsUpdate,
    #[serde(rename = "migration")]
    Migration,
    #[serde(rename = "bandwidth_scheduler_state_update")]
    BandwidthSchedulerStateUpdate,
    #[serde(rename = "contract_compilation_status_update")]
    ContractCompilationStatusUpdate,
    ///ExternalCallProcessing
    #[serde(rename = "external_call_processing")]
    ExternalCallProcessing { transaction_id: CryptoHash },
}
/**It is a [serializable view] of [`StateChangeKind`].

[serializable view]: ./index.html
[`StateChangeKind`]: ../types/struct.StateChangeKind.html*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type", content = "account_id")]
pub enum StateChangeKindView {
    ///AccountTouched
    #[serde(rename = "account_touched")]
    AccountTouched(AccountId),
    ///AccessKeyTouched
    #[serde(rename = "access_key_touched")]
    AccessKeyTouched(AccountId),
    ///DataTouched
    #[serde(rename = "data_touched")]
    DataTouched(AccountId),
    ///ContractCodeTouched
    #[serde(rename = "contract_code_touched")]
    ContractCodeTouched(AccountId),
}
///`StateChangeWithCauseView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum StateChangeWithCauseView {
    ///AccountUpdate
    #[serde(rename = "account_update")]
    AccountUpdate {
        cause: StateChangeCauseView,
        change: StateChangeWithCauseViewChange,
    },
    ///AccountDeletion
    #[serde(rename = "account_deletion")]
    AccountDeletion {
        cause: StateChangeCauseView,
        change: StateChangeWithCauseViewChange,
    },
    ///AccessKeyUpdate
    #[serde(rename = "access_key_update")]
    AccessKeyUpdate {
        cause: StateChangeCauseView,
        change: StateChangeWithCauseViewChange,
    },
    ///AccessKeyDeletion
    #[serde(rename = "access_key_deletion")]
    AccessKeyDeletion {
        cause: StateChangeCauseView,
        change: StateChangeWithCauseViewChange,
    },
    ///GasKeyNonceUpdate
    #[serde(rename = "gas_key_nonce_update")]
    GasKeyNonceUpdate {
        cause: StateChangeCauseView,
        change: StateChangeWithCauseViewChange,
    },
    ///DataUpdate
    #[serde(rename = "data_update")]
    DataUpdate { cause: StateChangeCauseView, change: StateChangeWithCauseViewChange },
    ///DataDeletion
    #[serde(rename = "data_deletion")]
    DataDeletion { cause: StateChangeCauseView, change: StateChangeWithCauseViewChange },
    ///ContractCodeUpdate
    #[serde(rename = "contract_code_update")]
    ContractCodeUpdate {
        cause: StateChangeCauseView,
        change: StateChangeWithCauseViewChange,
    },
    ///ContractCodeDeletion
    #[serde(rename = "contract_code_deletion")]
    ContractCodeDeletion {
        cause: StateChangeCauseView,
        change: StateChangeWithCauseViewChange,
    },
}
///A view of the account
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StateChangeWithCauseViewChange {
    pub account_id: AccountId,
    ///Liquid (non-staked) account balance, in yoctoNEAR.
    pub amount: NearToken,
    /**The account's current bootstrap nonce, present only while it is
uninitialized. A self-signed state init, the one transaction such an
account can send, must use exactly `bootstrap_nonce + 1`. This is the
only way for a client to learn it: there is no access key to query.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bootstrap_nonce: ::std::option::Option<u64>,
    ///Hash of the deployed contract code; the all-`1`s hash when no contract is deployed.
    pub code_hash: CryptoHash,
    ///Set when the account uses a global contract referenced by the deploying account id.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub global_contract_account_id: ::std::option::Option<AccountId>,
    ///Set when the account uses a global contract referenced by code hash.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub global_contract_hash: ::std::option::Option<CryptoHash>,
    ///Staked balance locked for validation, in yoctoNEAR.
    pub locked: NearToken,
    /**Whether the account is initialized. Only a universal account can be
uninitialized: it has no access keys, code or data until a
`UniversalStateInit` arrives. Omitted for initialized accounts.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<AccountState>,
    ///Deprecated and unused. TODO(2271): remove.
    #[serde(default)]
    pub storage_paid_at: u64,
    ///Total storage used by the account, in bytes.
    pub storage_usage: u64,
}
///`StateChangesRequestView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "changes_type")]
pub enum StateChangesRequestView {
    ///AccountChanges
    #[serde(rename = "account_changes")]
    AccountChanges { account_ids: ::std::vec::Vec<AccountId> },
    ///SingleAccessKeyChanges
    #[serde(rename = "single_access_key_changes")]
    SingleAccessKeyChanges { keys: ::std::vec::Vec<AccountWithPublicKey> },
    ///AllAccessKeyChanges
    #[serde(rename = "all_access_key_changes")]
    AllAccessKeyChanges { account_ids: ::std::vec::Vec<AccountId> },
    ///ContractCodeChanges
    #[serde(rename = "contract_code_changes")]
    ContractCodeChanges { account_ids: ::std::vec::Vec<AccountId> },
    ///DataChanges
    #[serde(rename = "data_changes")]
    DataChanges { account_ids: ::std::vec::Vec<AccountId>, key_prefix_base64: StoreKey },
}
///The initial state of a `0s` or `0u` account, as its state-init action carries it.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StateInitView {
    #[serde(rename = "deterministic")]
    Deterministic {
        code: GlobalContractIdentifierView,
        data: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    },
    #[serde(rename = "universal")]
    Universal(RawStateInit),
}
impl ::std::convert::From<RawStateInit> for StateInitView {
    fn from(value: RawStateInit) -> Self {
        Self::Universal(value)
    }
}
///Item of the state, key and value are serialized in base64 and proof for inclusion of given state item.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StateItem {
    pub key: StoreKey,
    pub value: StoreValue,
}
///`StateSyncConfig`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StateSyncConfig {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub concurrency: ::std::option::Option<SyncConcurrency>,
    ///`none` value disables state dump to external storage.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub dump: ::std::option::Option<DumpConfig>,
    ///Zstd compression level for state parts.
    #[serde(default = "defaults::default_u64::<i32, 1>")]
    pub parts_compression_lvl: i32,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sync: ::std::option::Option<SyncConfig>,
}
impl ::std::default::Default for StateSyncConfig {
    fn default() -> Self {
        Self {
            concurrency: Default::default(),
            dump: Default::default(),
            parts_compression_lvl: defaults::default_u64::<i32, 1>(),
            sync: Default::default(),
        }
    }
}
///`StatusSyncInfo`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StatusSyncInfo {
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub earliest_block_hash: ::std::option::Option<CryptoHash>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub earliest_block_height: ::std::option::Option<u64>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub earliest_block_time: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub epoch_id: ::std::option::Option<EpochId>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub epoch_start_height: ::std::option::Option<u64>,
    pub latest_block_hash: CryptoHash,
    pub latest_block_height: u64,
    pub latest_block_time: ::std::string::String,
    pub latest_state_root: CryptoHash,
    pub syncing: bool,
}
/**Errors which may occur during working with trie storages, storing
trie values (trie nodes and state values) by their hashes.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum StorageError {
    ///Key-value db internal failure
    StorageInternalError,
    ///Requested trie value by its hash which is missing in storage.
    MissingTrieValue(MissingTrieValue),
    /**Found trie node which shouldn't be part of state. Raised during
validation of state sync parts where incorrect node was passed.
TODO (#8997): consider including hash of trie node.*/
    UnexpectedTrieValue,
    /**Either invalid state or key-value db is corrupted.
For PartialStorage it cannot be corrupted.
Error message is unreliable and for debugging purposes only. It's also probably ok to
panic in every place that produces this error.
We can check if db is corrupted by verifying everything in the state trie.*/
    StorageInconsistentState(::std::string::String),
    /**Flat storage error, meaning that it doesn't support some block anymore.
We guarantee that such block cannot become final, thus block processing
must resume normally.*/
    FlatStorageBlockNotSupported(::std::string::String),
    ///In-memory trie could not be loaded for some reason.
    MemTrieLoadingError(::std::string::String),
    /**A read would record more of the trie than the recording budget set on it allows.
See `TrieUpdate::with_recording_budget`.*/
    RecordingBudgetExceeded {
        ///The budget, in bytes of recorded storage proof.
        limit: u64,
    },
}
impl ::std::convert::From<MissingTrieValue> for StorageError {
    fn from(value: MissingTrieValue) -> Self {
        Self::MissingTrieValue(value)
    }
}
///Describes cost of storage per block
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StorageUsageConfigView {
    ///Number of bytes for an account record, including rounding up for account id.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_bytes_account: ::std::option::Option<u64>,
    ///Additional number of bytes for a k/v record
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub num_extra_bytes_record: ::std::option::Option<u64>,
}
impl ::std::default::Default for StorageUsageConfigView {
    fn default() -> Self {
        Self {
            num_bytes_account: Default::default(),
            num_extra_bytes_record: Default::default(),
        }
    }
}
/**This type is used to mark keys (arrays of bytes) that are queried from store.

NOTE: Currently, this type is only used in the view_client and RPC to be able to transparently
pretty-serialize the bytes arrays as base64-encoded strings (see `serialize.rs`).*/
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct StoreKey(pub ::std::string::String);
impl ::std::ops::Deref for StoreKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StoreKey> for ::std::string::String {
    fn from(value: StoreKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for StoreKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for StoreKey {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for StoreKey {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
/**This type is used to mark values returned from store (arrays of bytes).

NOTE: Currently, this type is only used in the view_client and RPC to be able to transparently
pretty-serialize the bytes arrays as base64-encoded strings (see `serialize.rs`).*/
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[serde(transparent)]
pub struct StoreValue(pub ::std::string::String);
impl ::std::ops::Deref for StoreValue {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StoreValue> for ::std::string::String {
    fn from(value: StoreValue) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for StoreValue {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::str::FromStr for StoreValue {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
impl ::std::fmt::Display for StoreValue {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
///`SyncCheckpoint`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SyncCheckpoint {
    #[serde(rename = "genesis")]
    Genesis,
    #[serde(rename = "earliest_available")]
    EarliestAvailable,
}
impl ::std::fmt::Display for SyncCheckpoint {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Genesis => f.write_str("genesis"),
            Self::EarliestAvailable => f.write_str("earliest_available"),
        }
    }
}
impl ::std::str::FromStr for SyncCheckpoint {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "genesis" => Ok(Self::Genesis),
            "earliest_available" => Ok(Self::EarliestAvailable),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SyncCheckpoint {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SyncCheckpoint {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SyncCheckpoint {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`SyncConcurrency`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SyncConcurrency {
    /**Maximum number of "apply parts" tasks that can be performed in parallel.
This is a very disk-heavy task and therefore we set this to a low limit,
or else the rocksdb contention makes the whole server freeze up.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub apply: ::std::option::Option<u8>,
    /**Maximum number of "apply parts" tasks that can be performed in parallel
during catchup. We set this to a very low value to avoid overloading the
node while it is still performing normal tasks.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub apply_during_catchup: ::std::option::Option<u8>,
    ///Maximum number of outstanding requests for decentralized state sync.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub peer_downloads: ::std::option::Option<u8>,
    /**The maximum parallelism to use per shard. This is mostly for fairness, because
the actual rate limiting is done by the TaskTrackers, but this is useful for
balancing the shards a little.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub per_shard: ::std::option::Option<u8>,
}
impl ::std::default::Default for SyncConcurrency {
    fn default() -> Self {
        Self {
            apply: Default::default(),
            apply_during_catchup: Default::default(),
            peer_downloads: Default::default(),
            per_shard: Default::default(),
        }
    }
}
///Configures how to fetch state parts during state sync.
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SyncConfig {
    ///Syncs state from the peers without reading anything from external storage.
    Peers,
}
impl ::std::fmt::Display for SyncConfig {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Peers => f.write_str("Peers"),
        }
    }
}
impl ::std::str::FromStr for SyncConfig {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Peers" => Ok(Self::Peers),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SyncConfig {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for SyncConfig {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SyncConfig {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`Tier1ProxyView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Tier1ProxyView {
    pub addr: ::std::string::String,
    pub peer_id: PublicKey,
}
/**Describes the expected behavior of the node regarding shard tracking.
If the node is an active validator, it will also track the shards it is responsible for as a validator.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum TrackedShardsConfig {
    ///Tracks no shards (light client).
    NoShards,
    ///Tracks arbitrary shards.
    Shards(::std::vec::Vec<ShardUId>),
    ///Tracks all shards.
    AllShards,
    ///Tracks shards that are assigned to given validator account.
    ShadowValidator(AccountId),
    /**Rotate between these sets of tracked shards.
Used to simulate the behavior of chunk only producers without staking tokens.*/
    Schedule(::std::vec::Vec<::std::vec::Vec<ShardId>>),
    ///Tracks shards that contain one of the given account.
    Accounts(::std::vec::Vec<AccountId>),
}
impl ::std::convert::From<::std::vec::Vec<ShardUId>> for TrackedShardsConfig {
    fn from(value: ::std::vec::Vec<ShardUId>) -> Self {
        Self::Shards(value)
    }
}
impl ::std::convert::From<AccountId> for TrackedShardsConfig {
    fn from(value: AccountId) -> Self {
        Self::ShadowValidator(value)
    }
}
impl ::std::convert::From<::std::vec::Vec<::std::vec::Vec<ShardId>>>
for TrackedShardsConfig {
    fn from(value: ::std::vec::Vec<::std::vec::Vec<ShardId>>) -> Self {
        Self::Schedule(value)
    }
}
impl ::std::convert::From<::std::vec::Vec<AccountId>> for TrackedShardsConfig {
    fn from(value: ::std::vec::Vec<AccountId>) -> Self {
        Self::Accounts(value)
    }
}
///A transaction of either kind, in a chunk, a tx status result or an indexer message.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum TransactionEnvelopeView {
    Signed {
        actions: ::std::vec::Vec<ActionView>,
        hash: CryptoHash,
        kind: ::std::string::String,
        nonce: u64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        nonce_index: ::std::option::Option<u16>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        nonce_mode: ::std::option::Option<NonceMode>,
        ///Deprecated, retained for backward compatibility.
        #[serde(default)]
        priority_fee: u64,
        public_key: PublicKey,
        receiver_id: AccountId,
        signature: Signature,
        signer_id: AccountId,
    },
    ExternalCall {
        contract_id: AccountId,
        kind: ::std::string::String,
        payload: ::std::string::String,
        ///The universal account state init this copy of the call carries.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        state_init: ::std::option::Option<::std::string::String>,
        ///The unique id of this copy of the call, its outcome id.
        transaction_id: CryptoHash,
    },
}
///`TransactionNonce`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum TransactionNonce {
    ///Simple nonce without index, used by ordinary access keys
    Nonce { nonce: u64 },
    ///Nonce with index, used by gas keys
    GasKeyNonce { nonce: u64, nonce_index: u16 },
}
///`TransferAction`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TransferAction {
    pub deposit: NearToken,
}
///Transfer NEAR to a gas key's balance
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TransferToGasKeyAction {
    ///Amount of NEAR to transfer to the gas key
    pub deposit: NearToken,
    ///The public key of the gas key to fund
    pub public_key: PublicKey,
}
/**The result of splitting a memtrie into two possibly even parts, according to `memory_usage`
stored in the trie nodes.

**NOTE: This is an artificial value calculated according to `TRIE_COST`. Hence, it does not
represent actual memory allocation, but the split ratio should be roughly consistent with that.***/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TrieSplit {
    ///Account ID representing the split path
    pub boundary_account: AccountId,
    ///Total `memory_usage` of the left part (excluding the split path)
    pub left_memory: u64,
    ///Total `memory_usage` of the right part (including the split path)
    pub right_memory: u64,
}
///Error returned in the ExecutionOutcome in case of failure
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum TxExecutionError {
    ///An error happened during Action execution
    ActionError(ActionError),
    ///An error happened during Transaction execution
    InvalidTxError(InvalidTxError),
}
impl ::std::convert::From<ActionError> for TxExecutionError {
    fn from(value: ActionError) -> Self {
        Self::ActionError(value)
    }
}
impl ::std::convert::From<InvalidTxError> for TxExecutionError {
    fn from(value: InvalidTxError) -> Self {
        Self::InvalidTxError(value)
    }
}
///`TxExecutionStatus`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum TxExecutionStatus {
    ///Transaction is waiting to be included into the block
    #[serde(rename = "NONE")]
    None,
    ///Transaction is included into the block. The block may be not finalized yet
    #[serde(rename = "INCLUDED")]
    Included,
    /**Transaction is included into the block +
All non-refund transaction receipts finished their execution.
The corresponding blocks for tx and each receipt may be not finalized yet*/
    #[serde(rename = "EXECUTED_OPTIMISTIC")]
    ExecutedOptimistic,
    ///Transaction is included into finalized block
    #[serde(rename = "INCLUDED_FINAL")]
    IncludedFinal,
    /**Transaction is included into finalized block +
All non-refund transaction receipts finished their execution.
The corresponding blocks for each receipt may be not finalized yet*/
    #[serde(rename = "EXECUTED")]
    Executed,
    /**Transaction is included into finalized block +
Execution of all transaction receipts is finalized, including refund receipts*/
    #[serde(rename = "FINAL")]
    Final,
}
impl ::std::fmt::Display for TxExecutionStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::None => f.write_str("NONE"),
            Self::Included => f.write_str("INCLUDED"),
            Self::ExecutedOptimistic => f.write_str("EXECUTED_OPTIMISTIC"),
            Self::IncludedFinal => f.write_str("INCLUDED_FINAL"),
            Self::Executed => f.write_str("EXECUTED"),
            Self::Final => f.write_str("FINAL"),
        }
    }
}
impl ::std::str::FromStr for TxExecutionStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "NONE" => Ok(Self::None),
            "INCLUDED" => Ok(Self::Included),
            "EXECUTED_OPTIMISTIC" => Ok(Self::ExecutedOptimistic),
            "INCLUDED_FINAL" => Ok(Self::IncludedFinal),
            "EXECUTED" => Ok(Self::Executed),
            "FINAL" => Ok(Self::Final),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for TxExecutionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for TxExecutionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TxExecutionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**Create a `0u` universal account from its state init. The receiver id must
equal `derive_universal_account_id(state_init)`; the attached `deposit`
covers the new account's storage staking.

The state init travels as the bytes the producer serialized, because the
receiver id commits to exactly those bytes. The typed [`UniversalStateInit`]
is a decoded view of them, used where the state has to be installed or priced.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UniversalStateInitAction {
    pub deposit: NearToken,
    pub state_init: RawStateInit,
}
///Use global contract action
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UseGlobalContractAction {
    pub contract_identifier: GlobalContractIdentifier,
}
///`ValidatorInfo`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ValidatorInfo {
    pub account_id: AccountId,
}
///Reasons for removing a validator from the validator set.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ValidatorKickoutReason {
    ///Deprecated
    #[serde(rename = "_UnusedSlashed")]
    UnusedSlashed,
    ///Validator didn't produce enough blocks.
    NotEnoughBlocks { expected: u64, produced: u64 },
    ///Validator didn't produce enough chunks.
    NotEnoughChunks { expected: u64, produced: u64 },
    ///Validator unstaked themselves.
    Unstaked,
    ///Validator stake is now below threshold
    NotEnoughStake { stake_u128: NearToken, threshold_u128: NearToken },
    ///Enough stake but is not chosen because of seat limits.
    DidNotGetASeat,
    ///Validator didn't produce enough chunk endorsements.
    NotEnoughChunkEndorsements { expected: u64, produced: u64 },
    /**Validator's last block proposal was for a protocol version older than
the network's voted protocol version.*/
    ProtocolVersionTooOld { network_version: u32, version: u32 },
}
///`ValidatorKickoutView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ValidatorKickoutView {
    pub account_id: AccountId,
    pub reason: ValidatorKickoutReason,
}
///`ValidatorStakeView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ValidatorStakeView {
    pub account_id: AccountId,
    pub public_key: PublicKey,
    pub stake: NearToken,
    pub validator_stake_struct_version: ::std::string::String,
}
///`ValidatorStakeViewV1`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ValidatorStakeViewV1 {
    pub account_id: AccountId,
    pub public_key: PublicKey,
    pub stake: NearToken,
}
///`ValidatorStakeViews`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ValidatorStakeViews(pub ::std::vec::Vec<ValidatorStakeView>);
impl ::std::ops::Deref for ValidatorStakeViews {
    type Target = ::std::vec::Vec<ValidatorStakeView>;
    fn deref(&self) -> &::std::vec::Vec<ValidatorStakeView> {
        &self.0
    }
}
impl ::std::convert::From<ValidatorStakeViews> for ::std::vec::Vec<ValidatorStakeView> {
    fn from(value: ValidatorStakeViews) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<ValidatorStakeView>> for ValidatorStakeViews {
    fn from(value: ::std::vec::Vec<ValidatorStakeView>) -> Self {
        Self(value)
    }
}
///Data structure for semver version and github tag or commit.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Version {
    pub build: ::std::string::String,
    pub commit: ::std::string::String,
    #[serde(default)]
    pub rustc_version: ::std::string::String,
    pub version: ::std::string::String,
}
/**Versions of the delegate action carried by `Action::DelegateV2`. New
versions add a variant here rather than a new `Action` variant. The variant
is part of the signed payload, so a signature can't be ambiguous across
versions.*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum VersionedDelegateActionPayload {
    V2(DelegateActionV2),
}
impl ::std::convert::From<DelegateActionV2> for VersionedDelegateActionPayload {
    fn from(value: DelegateActionV2) -> Self {
        Self::V2(value)
    }
}
///`VersionedSignedDelegateAction`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VersionedSignedDelegateAction {
    pub delegate_action: VersionedDelegateActionPayload,
    pub signature: Signature,
}
///`VmConfigView`
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VmConfigView {
    ///See [VMConfig::bls12381_not_in_group_fix](crate::vm::Config::bls12381_not_in_group_fix).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub bls12381_not_in_group_fix: ::std::option::Option<bool>,
    ///Costs for runtime externals
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ext_costs: ::std::option::Option<ExtCostsConfigView>,
    ///See [VMConfig::fix_contract_loading_cost](crate::vm::Config::fix_contract_loading_cost).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub fix_contract_loading_cost: ::std::option::Option<bool>,
    ///Gas cost of a growing memory by single page.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub grow_mem_cost: ::std::option::Option<u32>,
    /**Describes limits for VM and Runtime.

TODO: Consider changing this to `VMLimitConfigView` to avoid dependency
on runtime.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub limit_config: ::std::option::Option<LimitConfig>,
    ///Base gas cost of a linear operation
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub linear_op_base_cost: ::std::option::Option<u64>,
    ///Unit gas cost of a linear operation
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub linear_op_unit_cost: ::std::option::Option<u64>,
    ///See [VMConfig::ml_dsa_verify_host_fn](crate::vm::Config::ml_dsa_verify_host_fn).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub ml_dsa_verify_host_fn: ::std::option::Option<bool>,
    ///Gas cost of a regular operation.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub regular_op_cost: ::std::option::Option<u32>,
    ///See [VMConfig::sha3_host_fns](crate::vm::Config::sha3_host_fns).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub sha3_host_fns: ::std::option::Option<bool>,
    ///See [VMConfig::universal_accounts](crate::vm::Config::universal_accounts).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub universal_accounts: ::std::option::Option<bool>,
    ///See [VMConfig::vm_kind](crate::vm::Config::vm_kind).
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub vm_kind: ::std::option::Option<VmKind>,
}
impl ::std::default::Default for VmConfigView {
    fn default() -> Self {
        Self {
            bls12381_not_in_group_fix: Default::default(),
            ext_costs: Default::default(),
            fix_contract_loading_cost: Default::default(),
            grow_mem_cost: Default::default(),
            limit_config: Default::default(),
            linear_op_base_cost: Default::default(),
            linear_op_unit_cost: Default::default(),
            ml_dsa_verify_host_fn: Default::default(),
            regular_op_cost: Default::default(),
            sha3_host_fns: Default::default(),
            universal_accounts: Default::default(),
            vm_kind: Default::default(),
        }
    }
}
///`VmKind`
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum VmKind {
    ///Wasmer 0.17.x VM. Gone now.
    Wasmer0,
    ///Wasmtime VM.
    Wasmtime,
    ///Wasmer 2.x VM.
    Wasmer2,
    ///NearVM.
    NearVm,
}
impl ::std::fmt::Display for VmKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Wasmer0 => f.write_str("Wasmer0"),
            Self::Wasmtime => f.write_str("Wasmtime"),
            Self::Wasmer2 => f.write_str("Wasmer2"),
            Self::NearVm => f.write_str("NearVm"),
        }
    }
}
impl ::std::str::FromStr for VmKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Wasmer0" => Ok(Self::Wasmer0),
            "Wasmtime" => Ok(Self::Wasmtime),
            "Wasmer2" => Ok(Self::Wasmer2),
            "NearVm" => Ok(Self::NearVm),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for VmKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for VmKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for VmKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///A kind of a trap happened during execution of a binary
///
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum WasmTrap {
    ///An `unreachable` opcode was executed.
    Unreachable,
    ///Call indirect incorrect signature trap.
    IncorrectCallIndirectSignature,
    ///Memory out of bounds trap.
    MemoryOutOfBounds,
    ///Call indirect out of bounds trap.
    #[serde(rename = "CallIndirectOOB")]
    CallIndirectOob,
    ///An arithmetic exception, e.g. divided by zero.
    IllegalArithmetic,
    ///Misaligned atomic access trap.
    MisalignedAtomicAccess,
    ///Indirect call to null.
    IndirectCallToNull,
    ///Stack overflow.
    StackOverflow,
    ///Generic trap.
    GenericTrap,
}
impl ::std::fmt::Display for WasmTrap {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unreachable => f.write_str("Unreachable"),
            Self::IncorrectCallIndirectSignature => {
                f.write_str("IncorrectCallIndirectSignature")
            }
            Self::MemoryOutOfBounds => f.write_str("MemoryOutOfBounds"),
            Self::CallIndirectOob => f.write_str("CallIndirectOOB"),
            Self::IllegalArithmetic => f.write_str("IllegalArithmetic"),
            Self::MisalignedAtomicAccess => f.write_str("MisalignedAtomicAccess"),
            Self::IndirectCallToNull => f.write_str("IndirectCallToNull"),
            Self::StackOverflow => f.write_str("StackOverflow"),
            Self::GenericTrap => f.write_str("GenericTrap"),
        }
    }
}
impl ::std::str::FromStr for WasmTrap {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Unreachable" => Ok(Self::Unreachable),
            "IncorrectCallIndirectSignature" => Ok(Self::IncorrectCallIndirectSignature),
            "MemoryOutOfBounds" => Ok(Self::MemoryOutOfBounds),
            "CallIndirectOOB" => Ok(Self::CallIndirectOob),
            "IllegalArithmetic" => Ok(Self::IllegalArithmetic),
            "MisalignedAtomicAccess" => Ok(Self::MisalignedAtomicAccess),
            "IndirectCallToNull" => Ok(Self::IndirectCallToNull),
            "StackOverflow" => Ok(Self::StackOverflow),
            "GenericTrap" => Ok(Self::GenericTrap),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WasmTrap {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<&::std::string::String> for WasmTrap {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WasmTrap {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**Withdraw NEAR from a gas key's balance to the account.

This action must only be available via transactions, not via contract execution
(there is no corresponding promise batch action host function).*/
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WithdrawFromGasKeyAction {
    ///Amount of NEAR to transfer from the gas key
    pub amount: NearToken,
    ///The public key of the gas key to withdraw from
    pub public_key: PublicKey,
}
///Configuration specific to ChunkStateWitness.
///
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WitnessConfigView {
    /**Maximum size of transactions contained inside ChunkStateWitness.

A witness contains transactions from both the previous chunk and the current one.
This parameter limits the sum of sizes of transactions from both of those chunks.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub combined_transactions_size_limit: ::std::option::Option<u32>,
    /**Size limit for storage proof generated while executing receipts in a chunk.
After this limit is reached we defer execution of any new receipts.*/
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub main_storage_proof_size_soft_limit: ::std::option::Option<u64>,
    ///Soft size limit of storage proof used to validate new transactions in ChunkStateWitness.
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub new_transactions_validation_state_size_soft_limit: ::std::option::Option<u64>,
}
impl ::std::default::Default for WitnessConfigView {
    fn default() -> Self {
        Self {
            combined_transactions_size_limit: Default::default(),
            main_storage_proof_size_soft_limit: Default::default(),
            new_transactions_validation_state_size_soft_limit: Default::default(),
        }
    }
}
/// Generation of default values for serde.
pub mod defaults {
    pub(super) fn default_u64<T, const V: u64>() -> T
    where
        T: ::std::convert::TryFrom<u64>,
        <T as ::std::convert::TryFrom<u64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(V).unwrap()
    }
    pub(super) fn block_header_view_rent_paid() -> super::NearToken {
        super::NearToken("0".to_string())
    }
    pub(super) fn block_header_view_validator_reward() -> super::NearToken {
        super::NearToken("0".to_string())
    }
    pub(super) fn chunk_header_view_rent_paid() -> super::NearToken {
        super::NearToken("0".to_string())
    }
    pub(super) fn chunk_header_view_validator_reward() -> super::NearToken {
        super::NearToken("0".to_string())
    }
    pub(super) fn cloud_archival_writer_config_catch_up_throttle() -> super::DurationAsStdSchemaProvider {
        super::DurationAsStdSchemaProvider {
            nanos: 100000000_i32,
            secs: 1_i64,
        }
    }
    pub(super) fn cloud_archival_writer_config_polling_interval() -> super::DurationAsStdSchemaProvider {
        super::DurationAsStdSchemaProvider {
            nanos: 0_i32,
            secs: 5_i64,
        }
    }
    pub(super) fn execution_outcome_view_metadata() -> super::ExecutionMetadataView {
        super::ExecutionMetadataView {
            contracts: Default::default(),
            gas_profile: ::std::option::Option::None,
            version: 1_u32,
        }
    }
    pub(super) fn gc_config_gc_step_period() -> super::DurationAsStdSchemaProvider {
        super::DurationAsStdSchemaProvider {
            nanos: 500000000_i32,
            secs: 0_i64,
        }
    }
    pub(super) fn genesis_config_minimum_stake_ratio() -> [i32; 2usize] {
        [1_i32, 6250_i32]
    }
    pub(super) fn genesis_config_online_max_threshold() -> [i32; 2usize] {
        [99_i32, 100_i32]
    }
    pub(super) fn genesis_config_online_min_threshold() -> [i32; 2usize] {
        [9_i32, 10_i32]
    }
    pub(super) fn genesis_config_protocol_upgrade_stake_threshold() -> [i32; 2usize] {
        [4_i32, 5_i32]
    }
    pub(super) fn genesis_config_shard_layout() -> super::ShardLayout {
        super::ShardLayout::V2(super::ShardLayoutV2 {
            boundary_accounts: vec![],
            id_to_index_map: [("0".to_string(), 0_u32)].into_iter().collect(),
            index_to_id_map: [("0".to_string(), super::ShardId(0_u64))]
                .into_iter()
                .collect(),
            shard_ids: vec![super::ShardId(0_u64)],
            shards_parent_map: ::std::option::Option::None,
            shards_split_map: ::std::option::Option::None,
            version: 0_u32,
        })
    }
    pub(super) fn rpc_send_transaction_request_wait_until() -> super::TxExecutionStatus {
        super::TxExecutionStatus::ExecutedOptimistic
    }
    pub(super) fn rpc_transaction_status_request_signed_tx_base64_wait_until() -> super::TxExecutionStatus {
        super::TxExecutionStatus::ExecutedOptimistic
    }
    pub(super) fn rpc_transaction_status_request_tx_hash_sender_account_id_wait_until() -> super::TxExecutionStatus {
        super::TxExecutionStatus::ExecutedOptimistic
    }
    pub(super) fn runtime_config_view_account_creation_charge() -> super::NearToken {
        super::NearToken("0".to_string())
    }
    pub(super) fn runtime_config_view_external_calls_config() -> super::ExternalCallsConfigView {
        super::ExternalCallsConfigView {
            chunk_compute_share: [0_i32, 1_i32],
            chunk_storage_proof_share: [0_i32, 1_i32],
            chunk_transactions_size_share: [0_i32, 1_i32],
            max_call_recorded_size: 0_u32,
            max_call_size: 0_u64,
            max_calls_per_chunk: 0_u64,
        }
    }
    pub(super) fn runtime_config_view_min_gas_purchase_price() -> super::NearToken {
        super::NearToken("0".to_string())
    }
}