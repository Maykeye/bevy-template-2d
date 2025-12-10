import sys
import os
from typing import Optional
from PIL import Image, ImageColor
from dataclasses import dataclass
import argparse


@dataclass
class Parameters:
    filename: str
    sprite_width: int = 16
    sprite_height: int = 16
    erase_color: Optional[str] = None
    pad: int = 2
    fill_color: str = "#00000000"
    opt_output: Optional[str] = None

    @property
    def sprite_height_padded(self):
        return self.sprite_height + self.pad

    @property
    def sprite_width_padded(self):
        return self.sprite_width + self.pad

    @property
    def output(self):
        if self.opt_output:
            return self.opt_output
        base, ext = os.path.splitext(self.filename)
        return f"{base}_padded{ext}"


def pad(parms: Parameters):
    """
    Pad image by appending gaps after the original sprites in the sprite sheet, e.g.

    AAABBBCCC       AAA`BBB`CCC
    AAABBBCCC  -->  AAA`BBB`CCC
    DDDEEEFFF       ```````````
    DDDEEEFFF       DDD`EEE`FFF
                    DDD`EEE`FFF


    where ` - padding (1 px size),
    A, B, C, D, E, F sprites  (3x2 px sprites in 3x2 grid)
    """
    img = Image.open(parms.filename).convert("RGBA")

    # TODO: we assume sprite sheet is small enough to not jump to numpy
    fill_color = ImageColor.getcolor(parms.fill_color, "RGBA")
    if str(parms.erase_color) != "None":
        replace_from = ImageColor.getcolor(parms.erase_color, "RGBA")
        data = img.getdata()
        new_data = [fill_color if item == replace_from else item for item in data]
        img.putdata(new_data)  # type: ignore

    assert img.width % parms.sprite_width == 0, "proper horizontal size expected"
    assert img.height % parms.sprite_height == 0, "proper vertical size expected"

    n_rows = img.height // parms.sprite_height
    n_sprites_per_row = img.width // parms.sprite_width

    new_width = n_sprites_per_row * parms.sprite_width_padded - parms.pad
    new_height = n_rows * parms.sprite_height_padded - parms.pad

    new_img = Image.new("RGBA", (new_width, new_height), fill_color)

    for row in range(n_rows):
        y_from = parms.sprite_height * row
        y_to = y_from + parms.sprite_height

        if row == 1:
            print(f"{y_from=}..{y_to=}")

        for col in range(n_sprites_per_row):
            x_from = parms.sprite_width * col
            x_to = x_from + parms.sprite_width
            sprite = img.crop((x_from, y_from, x_to, y_to))
            dst_x = col * parms.sprite_width_padded
            dst_y = row * parms.sprite_height_padded
            new_img.paste(sprite, (dst_x, dst_y))

    if parms.opt_output:
        output = parms.opt_output
    else:
        base, ext = os.path.splitext(parms.filename)
        output = f"{base}_padded{ext}"

    new_img.save(output)
    print(f"Saved to: {output} ({img.size} -> {new_img.size})")


def parse_arguments() -> Parameters:
    parser = argparse.ArgumentParser(
        formatter_class=argparse.ArgumentDefaultsHelpFormatter
    )
    parser.add_argument(
        "filename",
        help="filename to read from; output will be saved into filename_padded.extensino (eg font.png -> font_padded.png)",
    )

    parser.add_argument(
        "-O",
        "--output",
        type=str,
        help="output filename. If not set will use input filename with _padded suffix",
    )

    parser.add_argument(
        "--pad",
        type=int,
        default=Parameters.pad,
        help="padding between output sprites (first sprite is at (0,0); neighbours are x at (width+pad, 0) and (0, (height+pad))",
    )
    parser.add_argument(
        "--sprite-size",
        type=str,
        default=f"{Parameters.sprite_width}x{Parameters.sprite_height}",
        help="sprite size in form of <width>x<height>, eg 8x16",
    )

    parser.add_argument(
        "--fill-color",
        type=str,
        default=Parameters.fill_color,
        help="create output image with given color, pad will use it",
    )
    parser.add_argument(
        "--erase-color",
        type=str,
        default=Parameters.erase_color,
        help="if input background instead of transparent uses some color, we can erase it to pad color, eg #000",
    )

    args = parser.parse_args()

    sprite_size = args.sprite_size.split("x")

    return Parameters(
        filename=args.filename,
        pad=args.pad,
        sprite_width=int(sprite_size[0]),
        sprite_height=int(sprite_size[1]),
        fill_color=args.fill_color,
        erase_color=args.erase_color,
        opt_output=args.output,
    )


def run_defaults():
    def do(filename, w, h, erase_color: str = "None"):
        parms = Parameters(
            filename, w, h, erase_color, opt_output=f"../padded/{filename}"
        )
        return pad(parms)

    do("./moderndos-16x32.png", 16, 32, "black")
    do("./SpriteSheet.png", 32, 32)


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--export":
        run_defaults()
    else:
        pad(parse_arguments())
