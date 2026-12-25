//! The small pictures the Ruztpi applications draw by hand: rows of text, one character per
//! pixel, coloured with [`color`]. A space, or any character without a colour, is transparent.

/// Colour (0xRRGGBB) of a character of a picture.
pub fn color(b: u8) -> Option<u32> {
    Some(match b {
        b'#' => 0x000000,
        b'w' => 0xffffff,
        b'b' => 0x296931,
        b't' => 0x8c1842,
        b'c' => 0x00ffff,
        b'g' => 0x008000,
        b'y' => 0xffff00,
        b'o' => 0xffffff,
        b'd' => 0x808000,
        _ => return None,
    })
}

/// Tick of a menu item.
pub const CHECK: [&str; 6] = [
    "      #",
    "     ##",
    "#   ## ",
    "## ##  ",
    " ###   ",
    "  #    ",
];

/// A key, for password boxes.
pub const KEY: [&str; 16] = [
    "                ",
    "                ",
    "  ####          ",
    " #yyyy#         ",
    "#yy##yy#        ",
    "#y#  #y########",
    "#y#  #yyyyyyyyy#",
    "#yy##yy####y#y#",
    " #yyyy#    #d#d#",
    "  ####     # # #",
    "                ",
    "                ",
    "                ",
    "                ",
    "                ",
    "                ",
];

/// A folder in a file list.
pub const FOLDER: [&str; 11] = [
    "  ####          ",
    " #yyyy#         ",
    "#yyyyyy#######  ",
    "#yoyoyoyoyoyoy# ",
    "#oyoyoyoyoyoyo# ",
    "#yoyoyoyoyoyoy# ",
    "#oyoyoyoyoyoyo# ",
    "#yoyoyoyoyoyoy# ",
    "#oyoyoyoyoyoyo# ",
    "#yoyoyoyoyoyoy# ",
    "############### ",
];

/// A picture file in a file list.
pub const PICTURE: [&str; 16] = [
    "                ",
    "################",
    "#wwwwwwwwwwwwww#",
    "#wccccccccccccw#",
    "#wccccccccyyccw#",
    "#wccccccccyyccw#",
    "#wccccgcccccccw#",
    "#wcccgggccccccw#",
    "#wccgggggccgccw#",
    "#wcgggggggggggw#",
    "#wggggggggggggw#",
    "#wggggggggggggw#",
    "#wwwwwwwwwwwwww#",
    "################",
    "                ",
    "                ",
];

/// A document in a file list.
pub const DOCUMENT: [&str; 16] = [
    "                ",
    "  #########     ",
    "  #wwwwwww##    ",
    "  #wwwwwww#w#   ",
    "  #wwwwwww####  ",
    "  #wwwwwwwwww#  ",
    "  #wttttttttw#  ",
    "  #wwwwwwwwww#  ",
    "  #wttttttttw#  ",
    "  #wwwwwwwwww#  ",
    "  #wttttttwww#  ",
    "  #wwwwwwwwww#  ",
    "  #wwwwwwwwww#  ",
    "  ############  ",
    "                ",
    "                ",
];

/// An archive (zip, tar.gz, tar.bz2) in a file list: a box with a zip fastener.
pub const ARCHIVE: [&str; 16] = [
    "                ",
    "  ############  ",
    " #yyyyy##yyyyy# ",
    "################",
    "#ddddd#ww#ddddd#",
    " #yyyyww##yyyy# ",
    " #yyyy##wwyyyy# ",
    " #yyyyww##yyyy# ",
    " #yyyy##wwyyyy# ",
    " #yyy######yyy# ",
    " #yyy#wwww#yyy# ",
    " #yyy######yyy# ",
    " #yyyyyyyyyyyy# ",
    " #yyyyyyyyyyyy# ",
    " ############## ",
    "                ",
];

/// Toolbar: open a file.
pub const OPEN: [&str; 16] = [
    "                ",
    "          ###   ",
    "         #   # #",
    "              ##",
    "  ###        ###",
    " #yoy#######    ",
    " #oyoyoyoyo#    ",
    " #yoyoyoyoy#    ",
    " #oyo###########",
    " #yo#ddddddddd# ",
    " #o#ddddddddd#  ",
    " ##ddddddddd#   ",
    " ###########    ",
    "                ",
    "                ",
    "                ",
];

/// Toolbar: previous.
pub const PREVIOUS: [&str; 16] = [
    "                ",
    "       b        ",
    "      bb        ",
    "     bbb        ",
    "    bbbb        ",
    "   bbbbbbbbbbbb ",
    "  bbbbbbbbbbbbb ",
    " bbbbbbbbbbbbbb ",
    " bbbbbbbbbbbbbb ",
    "  bbbbbbbbbbbbb ",
    "   bbbbbbbbbbbb ",
    "    bbbb        ",
    "     bbb        ",
    "      bb        ",
    "       b        ",
    "                ",
];

/// Toolbar: next.
pub const NEXT: [&str; 16] = [
    "                ",
    "        b       ",
    "        bb      ",
    "        bbb     ",
    "        bbbb    ",
    " bbbbbbbbbbbb   ",
    " bbbbbbbbbbbbb  ",
    " bbbbbbbbbbbbbb ",
    " bbbbbbbbbbbbbb ",
    " bbbbbbbbbbbbb  ",
    " bbbbbbbbbbbb   ",
    "        bbbb    ",
    "        bbb     ",
    "        bb      ",
    "        b       ",
    "                ",
];

/// Toolbar: zoom in.
pub const ZOOM_IN: [&str; 16] = [
    "     #####      ",
    "   ##wwwww##    ",
    "  #wwwwwwwww#   ",
    "  #wwwwbwwww#   ",
    " #wwwwwbwwwww#  ",
    " #wwwwwbwwwww#  ",
    " #wwbbbbbbbww#  ",
    " #wwwwwbwwwww#  ",
    " #wwwwwbwwwww#  ",
    "  #wwwwbwwww#   ",
    "  #wwwwwwwww##  ",
    "   ##wwwww##### ",
    "     #####  ####",
    "             ###",
    "              # ",
    "                ",
];

/// Toolbar: zoom out.
pub const ZOOM_OUT: [&str; 16] = [
    "     #####      ",
    "   ##wwwww##    ",
    "  #wwwwwwwww#   ",
    "  #wwwwwwwww#   ",
    " #wwwwwwwwwww#  ",
    " #wwwwwwwwwww#  ",
    " #wwbbbbbbbww#  ",
    " #wwwwwwwwwww#  ",
    " #wwwwwwwwwww#  ",
    "  #wwwwwwwww#   ",
    "  #wwwwwwwww##  ",
    "   ##wwwww##### ",
    "     #####  ####",
    "             ###",
    "              # ",
    "                ",
];

/// Toolbar: actual size.
pub const ACTUAL: [&str; 16] = [
    "                ",
    "################",
    "#wwwwwwwwwwwwww#",
    "#wwwwwwwwwwwwww#",
    "#wwwbwwwwwwbwww#",
    "#wwbbwwwwwbbwww#",
    "#wbwbwwwwbwbwww#",
    "#wwwbwwwwwwbwww#",
    "#wwwbwwbwwwbwww#",
    "#wwwbwwwwwwbwww#",
    "#wwwbwwbwwwbwww#",
    "#wbbbbbwwbbbbbw#",
    "#wwwwwwwwwwwwww#",
    "#wwwwwwwwwwwwww#",
    "################",
    "                ",
];

/// Toolbar: fit to window.
pub const FIT: [&str; 16] = [
    "                ",
    "################",
    "#bbbwwwwwwwwbbb#",
    "#bbwwwwwwwwwwbb#",
    "#bwbwwwwwwwwbwb#",
    "#wwwttttttttwww#",
    "#wwwttttttttwww#",
    "#wwwttttttttwww#",
    "#wwwttttttttwww#",
    "#wwwttttttttwww#",
    "#bwbwwwwwwwwbwb#",
    "#bbwwwwwwwwwwbb#",
    "#bbbwwwwwwwwbbb#",
    "################",
    "                ",
    "                ",
];

/// Toolbar: fit to width.
pub const FIT_WIDTH: [&str; 16] = [
    "                ",
    "  ############  ",
    "  #wwwwwwwwww#  ",
    "  #wttttttttw#  ",
    "  #wwwwwwwwww#  ",
    "  #wwwwwwwwww#  ",
    "  #wwbwwwwbww#  ",
    "  #wbbwwwwbbw#  ",
    "  #bbbbbbbbbb#  ",
    "  #wbbwwwwbbw#  ",
    "  #wwbwwwwbww#  ",
    "  #wwwwwwwwww#  ",
    "  #wttttttttw#  ",
    "  #wwwwwwwwww#  ",
    "  ############  ",
    "                ",
];

/// Toolbar: whole page.
pub const FIT_PAGE: [&str; 16] = [
    "                ",
    "  ############  ",
    "  #bbbwwwwbbb#  ",
    "  #bbwwwwwwbb#  ",
    "  #bwbwwwwbwb#  ",
    "  #wwwwwwwwww#  ",
    "  #wwttttttww#  ",
    "  #wwwwwwwwww#  ",
    "  #wwttttttww#  ",
    "  #wwwwwwwwww#  ",
    "  #bwbwwwwbwb#  ",
    "  #bbwwwwwwbb#  ",
    "  #bbbwwwwbbb#  ",
    "  ############  ",
    "                ",
    "                ",
];

/// Toolbar: find.
pub const FIND: [&str; 16] = [
    "                ",
    "  ###     ###   ",
    "  #w#     #w#   ",
    "  ###     ###   ",
    " #####   #####  ",
    " #w###   #w###  ",
    "#w#####.#w##### ",
    "#w############# ",
    "#w#####.#w##### ",
    "#w#####.#w##### ",
    "#w##### #w##### ",
    " #####   #####  ",
    "                ",
    "                ",
    "                ",
    "                ",
];

/// Toolbar: rotate left.
pub const ROTATE_LEFT: [&str; 16] = [
    "                ",
    "   b  bbbb      ",
    "   bbb    bb    ",
    "   bb       b   ",
    "   bbb          ",
    "                ",
    "     #########  ",
    "    ##wwwwwww#  ",
    "   #wwwwwwwww#  ",
    "   #wwwwwwgww#  ",
    "   #wwgwwgggw#  ",
    "   #wgggggggg#  ",
    "   #ggggggggg#  ",
    "   ###########  ",
    "                ",
    "                ",
];

/// Toolbar: rotate right.
pub const ROTATE_RIGHT: [&str; 16] = [
    "                ",
    "      bbbb  b   ",
    "    bb    bbb   ",
    "   b       bb   ",
    "          bbb   ",
    "                ",
    "  #########     ",
    "  #wwwwwww##    ",
    "  #wwwwwwwww#   ",
    "  #wwgwwwwww#   ",
    "  #wgggwwgww#   ",
    "  #ggggggggw#   ",
    "  #ggggggggg#   ",
    "  ###########   ",
    "                ",
    "                ",
];

/// Toolbar: slide show.
pub const SLIDE_SHOW: [&str; 16] = [
    "################",
    " #wwwwwwwwwwww# ",
    " #wwwwwwwwwwww# ",
    " #wwwwbwwwwwww# ",
    " #wwwwbbwwwwww# ",
    " #wwwwbbbbwwww# ",
    " #wwwwbbbbbwww# ",
    " #wwwwbbbbwwww# ",
    " #wwwwbbwwwwww# ",
    " #wwwwbwwwwwww# ",
    " #wwwwwwwwwwww# ",
    "################",
    "       ##       ",
    "      #  #      ",
    "     #    #     ",
    "    #      #    ",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_fit_in_sixteen_pixels() {
        let all: [&[&str]; 19] = [
            &KEY, &ARCHIVE, &CHECK, &FOLDER, &PICTURE, &DOCUMENT, &OPEN, &PREVIOUS, &NEXT, &ZOOM_IN, &ZOOM_OUT, &ACTUAL, &FIT, &FIT_WIDTH, &FIT_PAGE, &FIND, &ROTATE_LEFT, &ROTATE_RIGHT, &SLIDE_SHOW,
        ];
        for art in all {
            assert!(art.len() <= 16 && art.iter().all(|row| row.len() <= 16));
        }
    }
}
