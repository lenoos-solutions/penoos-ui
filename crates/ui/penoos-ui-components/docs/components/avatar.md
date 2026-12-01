# Avatar

An avatar is a round picture of a person. When there is no picture, it shows the person's initials. Its accessible name is always the person's name, so a screen reader reads "Ada Lovelace" and not two letters.

## When to use

- To show who a user or a comment author is, in a list, a header, or a chat.
- Next to a name, when the name is already visible. The avatar then repeats the name for screen readers, which is fine.
- Do not use an avatar for a product or a document picture. Use an [image](image.md).
- Do not use an avatar as a button on its own. Wrap it in a button or a link that says what happens.

## Example

```rust
use penoos_ui_components::{avatar, AvatarProps, AvatarSize};

let with_picture = avatar(
    r,
    AvatarProps::new("Ada Lovelace").src("/people/ada.png").size(AvatarSize::Lg),
);
let with_initials = avatar(r, AvatarProps::new("Grace Hopper"));
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `name` | `&str` (argument to `AvatarProps::new`) | required | The person's name. It is the alt text of the picture, the accessible name of the initials, and the source of the initials. |
| `src` | `&str` (`AvatarProps::src`) | none | The picture's URL. When unset, the avatar shows initials. |
| `size` | `AvatarSize` (`AvatarProps::size`) | `Md` | The size of the avatar. |
| `status` | `AvatarStatus` (`AvatarProps::status`) | none | A dot at the corner: `Online`, `Away`, `Busy`, or `Offline`. |

## Variants

`AvatarSize`:

- `Sm`: 24 pixels, for dense lists.
- `Md`: 40 pixels, the default, for a row or a comment.
- `Lg`: 56 pixels, for a profile header.
- `Xl`: 80 pixels, for a profile page.

The size sets a class, `penoos-avatar--sm`, `--md`, `--lg`, or `--xl`, which the stylesheet turns into a width and height.

## Behavior

- **Initials:** the first letter of the first two words, in upper case. "Grace Brewster Hopper" gives "GB". A one-word name gives one letter.
- **Picture:** a `span` with `role="img"` named by the person's name. An image picture holds an `img` with empty alt text, so the name is read once. The picture is not focusable.
- **Keyboard and pointer:** an avatar is not focusable and does not respond to clicks. It has no keyboard behavior of its own.
- **Accessibility:** an initials avatar is a `role="img"` with the name as its label, so the letters are not read one by one. A picture avatar is read as an image named by the person's name.
- **Loading:** while a picture loads, the picture has the `penoos-shimmer` class. The class is removed when the picture loads or fails.
- **Fallback:** when the picture fails to load, the image is replaced by the initials, so a broken image never shows.
- **Status:** the dot is a `role="img"` labelled with the status, such as "Busy". It is a sibling of the picture, so assistive technology reads it.
- **Group:** `avatar_group(r, people, max)` lays out up to `max` avatars that overlap. The rest are counted in a "+N" element labelled "N more".

## Related

- [Image](image.md) is for any other picture.
- [Badge](badge.md) can sit beside an avatar to show a status.

## Tests

Unit (`src/avatar.rs`):

- `avatar_without_src_shows_initials_labelled_by_name`
- `avatar_with_src_is_an_image_with_the_name_as_alt`
- `initials_use_at_most_two_words_and_one_word_gives_one_letter`
- `each_size_selects_its_class`
- `picture_shimmers_until_it_loads`
- `a_failed_picture_is_replaced_by_initials`
- `status_dot_is_a_labelled_sibling_of_the_picture`
- `avatar_group_overlaps_up_to_the_limit_and_counts_the_rest`

Integration (`tests/extended.rs`):

- `avatar_uses_initials_without_an_image_and_alt_with_an_image`

## Not yet

None for this component.
