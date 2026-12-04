#pragma once

#include "../types.h"

/**
 * @brief Returns how far the equipped light source reaches when burning.
 *
 * @return Light radius in Moria distance units; 1 for unknown light items.
 */
long C_player_light_radius(void);

/**
 * @brief Lists the map cells visible from a point within a radius.
 *
 * Walls are included, but cells behind them are not.
 *
 * @param y Origin row.
 * @param x Origin column.
 * @param radius Maximum Moria distance from the origin.
 * @param out Buffer that receives the visible cells.
 * @param capacity Number of entries `out` can hold.
 * @return Number of cells written to `out`, at most `capacity`.
 */
long C_dungeon_field_of_view(long y, long x, long radius, coords *out,
                             long capacity);

/*{ Package for moving the character's light about the screen     }*/
/*{ Three cases : Normal, Finding, and Blind              -RAK-   }*/
/* (so what is that sub4 thing?) */
void dungeon_light_move(long y1, long x1, long y2, long x2);

  /*{ Room is lit, make it appear                           -RAK-   }*/
void dungeon_light_room(long y, long x);
