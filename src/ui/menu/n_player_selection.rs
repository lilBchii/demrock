use bevy::input_focus::{AutoFocus, InputFocus};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::Complete;

use crate::common::MultiplayerMode;
use crate::{
    states::Menu,
    ui::{
        font::FontAssets, header, nav_button, navigate, ui_root, Back, ClickUI, NavButton, H2_SIZE,
    },
};

#[derive(Component)]
pub(crate) enum MenuAction {
    Single,
    Two,
    Three,
    Four,
}

pub fn spawn_n_player_menu(
    mut commands: Commands,
    fonts: Res<FontAssets>,
    asset_server: Res<AssetServer>,
) {
    let (button_width, button_height) = (Val::Px(400.0), Val::Px(80.0));
    let border_image = asset_server.load("button.png");

    commands
        .spawn((ui_root("main menu"), DespawnOnExit(Menu::PlayerMenu)))
        .observe(navigate)
        .observe(update_state)
        .observe(go_back)
        .with_children(|parent| {
            parent.spawn(header(
                "Game mode",
                Val::Percent(15.0),
                H2_SIZE,
                fonts.default.clone(),
            ));
            parent
                .spawn(Node {
                    width: percent(100),
                    height: percent(85),
                    position_type: PositionType::Absolute,
                    top: Val::Percent(30.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Percent(5.0),
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn((
                        nav_button(
                            "1 Player",
                            button_width,
                            button_height,
                            fonts.default.clone(),
                            border_image.clone(),
                            MenuAction::Single,
                        ),
                        AutoFocus,
                    ));
                    parent.spawn(nav_button(
                        "2 Players",
                        button_width,
                        button_height,
                        fonts.default.clone(),
                        border_image.clone(),
                        MenuAction::Two,
                    ));
                    parent.spawn(nav_button(
                        "3 Players",
                        button_width,
                        button_height,
                        fonts.default.clone(),
                        border_image.clone(),
                        MenuAction::Three,
                    ));
                    parent.spawn(nav_button(
                        "4 Players",
                        button_width,
                        button_height,
                        fonts.default.clone(),
                        border_image.clone(),
                        MenuAction::Four,
                    ));
                });
        });
}

pub fn update_state(
    _click: On<Complete<ClickUI>>,
    input_focus: Res<InputFocus>,
    action: Query<&MenuAction, With<NavButton>>,
    mut players: ResMut<MultiplayerMode>,
    mut next_menu: ResMut<NextState<Menu>>,
) {
    if let Some(input_focus) = input_focus.get() {
        if let Ok(action) = action.get(input_focus) {
            *players = match action {
                MenuAction::Single => MultiplayerMode::Single,
                MenuAction::Two => MultiplayerMode::Two,
                MenuAction::Three => MultiplayerMode::Three,
                MenuAction::Four => MultiplayerMode::Four,
            };
            next_menu.set(Menu::ModeSelection);
        }
    }
}

pub fn go_back(_click: On<Complete<Back>>, mut next_menu: ResMut<NextState<Menu>>) {
    next_menu.set(Menu::Main);
}
