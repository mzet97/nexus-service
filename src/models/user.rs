use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
/// User.
pub struct User {
    /// Unique identifier.
    pub id: i64,
    /// Display name.
    pub name: String,
    /// E-mail address.
    pub email: String,
    /// Email verified at.
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    /// Hashed password (never stored or logged in plain text).
    pub password: PasswordHash,
    #[serde(skip)]
    /// Remember token.
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    /// Api token.
    pub api_token: Option<String>,
    #[default]
    /// Is platform admin.
    pub is_platform_admin: bool,
    /// When the record was created.
    pub created_at: Timestamp,
    /// When the record was last updated.
    pub updated_at: Timestamp,
}

/// User factory.
#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    /// Unverified.
    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    /// Platform admin.
    pub fn platform_admin(self) -> Self {
        self.state(|user, _| user.is_platform_admin(true))
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}
