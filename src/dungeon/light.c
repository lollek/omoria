#include <string.h>

#include "../debug.h"
#include "../floor.h"
#include "../io.h"
#include "../misc.h"
#include "../pascal.h"
#include "../player.h"
#include "../random.h"
#include "../screen.h"
#include "../term.h"
#include "../variables.h"

#include "light.h"


/* Big enough for the field of view of any light radius up to 7. */
#define LIGHT_CELLS_MAX 256

/* Cells currently lit by the player's light source (is_temporarily_lit). */
static coords lit_cells[LIGHT_CELLS_MAX];
static long lit_count;

static void ml__draw_spot(const long y, const long x) {
  if (!panel_contains(y, x))
    return;

  chtype tmp_char = test_light(y, x) ? loc_symbol(y, x) : ' ';
  if (player_flags.image > 0 && randint(12) == 1)
    tmp_char = (char)(randint(95) + 31);
  print(tmp_char, y, x);
}

/* Remember walls and light-revealed objects so they stay on the map. */
static void ml__memorize(const long y, const long x) {
  if (cave[y][x].is_permanently_lit || cave[y][x].fm)
    return;

  if (is_in(cave[y][x].fval, pwall_set)) {
    cave[y][x].is_permanently_lit = true;
  } else if (cave[y][x].tptr > 0 &&
             is_in(t_list[cave[y][x].tptr].tval, light_set)) {
    cave[y][x].fm = true;
  }
}

static long ml__field_of_view(const long y, const long x, const long radius,
                              coords out[LIGHT_CELLS_MAX]) {
  return C_dungeon_field_of_view(y, x, radius, out, LIGHT_CELLS_MAX);
}

/*
 * Turns off the player's light, copying the previously lit cells to `old`
 * so the caller can redraw them. Returns the number of copied cells.
 */
static long ml__turn_off_light(coords old[LIGHT_CELLS_MAX]) {
  long const count = lit_count;
  for (long i = 0; i < count; i++) {
    cave[lit_cells[i].y][lit_cells[i].x].is_temporarily_lit = false;
    old[i] = lit_cells[i];
  }
  lit_count = 0;
  return count;
}

static void ml__sub1_move_light(const long y1, const long x1, const long y2,
                                const long x2) {
  /*{ Normal movement                                   }*/
  coords old[LIGHT_CELLS_MAX];

  ENTER(("ml__sub1_move_light", "%d, %d, %d, %d", y1, x1, y2, x2));

  long const old_count = ml__turn_off_light(old);
  lit_count = ml__field_of_view(y2, x2, C_player_light_radius(), lit_cells);
  for (long i = 0; i < lit_count; i++) {
    cave[lit_cells[i].y][lit_cells[i].x].is_temporarily_lit = true;
    ml__memorize(lit_cells[i].y, lit_cells[i].x);
  }

  for (long i = 0; i < old_count; i++)
    ml__draw_spot(old[i].y, old[i].x);
  for (long i = 0; i < lit_count; i++)
    ml__draw_spot(lit_cells[i].y, lit_cells[i].x);
  ml__draw_spot(y1, x1);

  LEAVE("ml__sub1_move_light", "m");
}

static void ml__sub2_move_light(const long y2, const long x2) {
  /*{ When FIND_FLAG, light only permanent features     }*/
  coords cells[LIGHT_CELLS_MAX];

  ENTER(("ml__sub2_move_light", "%d, %d", y2, x2));

  long const old_count = ml__turn_off_light(cells);
  for (long i = 0; i < old_count; i++)
    ml__draw_spot(cells[i].y, cells[i].x);

  long const radius = player_light ? C_player_light_radius() : 1;
  long const count = ml__field_of_view(y2, x2, radius, cells);
  for (long i = 0; i < count; i++) {
    long const y = cells[i].y;
    long const x = cells[i].x;
    if (player_light)
      ml__memorize(y, x);
    if (cave[y][x].is_permanently_lit || cave[y][x].fm)
      ml__draw_spot(y, x);
  }

  LEAVE("ml__sub2_move_light", "m");
}

static void ml__sub3_move_light(const long y1, const long x1, const long y2,
                                const long x2) {
  /*{ When blinded, move only the player symbol...              }*/
  coords old[LIGHT_CELLS_MAX];

  ENTER(("ml__sub3_move_light", "%d, %d, %d, %d", y1, x1, y2, x1));

  ml__turn_off_light(old);
  print(' ', y1, x1);
  print('@', y2, x2);

  LEAVE("ml__sub3_move_light", "m");
}

static void ml__sub4_move_light(const long y1, const long x1, const long y2,
                                const long x2) {
  /*{ With no light, movement becomes involved...               }*/
  coords old[LIGHT_CELLS_MAX];

  ENTER(("ml__sub4_move_light", "%d, %d, %d, %d", y1, x1, y2, x2));

  long const old_count = ml__turn_off_light(old);
  for (long i = 0; i < old_count; i++) {
    if (test_light(old[i].y, old[i].x))
      lite_spot(old[i].y, old[i].x);
    else
      unlite_spot(old[i].y, old[i].x);
  }
  if (test_light(y1, x1))
    lite_spot(y1, x1);
  else
    unlite_spot(y1, x1);
  print('@', y2, x2);

  LEAVE("ml__sub4_move_light", "m");
}

void dungeon_light_move(const long y1, const long x1, const long y2,
                        const long x2) {

  if (player_flags.blind > 0) {
    ml__sub3_move_light(y1, x1, y2, x2); /* blind */
  } else if (C_mouse_travel_is_active()) {
    if (player_light)
      ml__sub1_move_light(y1, x1, y2, x2);
    else
      ml__sub4_move_light(y1, x1, y2, x2);
  } else if (find_flag) {
    ml__sub2_move_light(y2, x2); /* searching */
  } else if (!player_light) {
    ml__sub4_move_light(y1, x1, y2, x2); /* no light */
  } else {
    ml__sub1_move_light(y1, x1, y2, x2); /* normal */
  }
}

static void lr__find_light(const long y1, const long x1, const long y2,
                           const long x2) {
  obj_set room_floors;

  memset(room_floors, 0, sizeof(room_floors));
  room_floors[0] = ft_dark_open_floor;
  room_floors[1] = ft_light_open_floor;
  room_floors[2] = ft_water_on_room_floor;

  for (long i1 = y1; i1 <= y2; i1++) {
    for (long i2 = x1; i2 <= x2; i2++) {
      if (!is_in(cave[i1][i2].fval, room_floors))
        continue;

      for (long i3 = i1 - 1; i3 <= i1 + 1; i3++) {
        for (long i4 = i2 - 1; i4 <= i2 + 1; i4++)
          cave[i3][i4].is_permanently_lit = true;
      }

      if (cave[i1][i2].fval == ft_water_on_room_floor) {
        /* water on room floor */
        cave[i1][i2].fval = water_on_floor_lit.ftval;
        /* lit rm water on floor */
      } else {
        cave[i1][i2].fval = ft_light_open_floor;
        /* lit rm floor */
      }
    }
  }
}

void dungeon_light_room(const long param_y, const long param_x) {

  long const half_height = SCREEN_HEIGHT / 2;
  long const half_width = SCREEN_WIDTH / 2;
  long const start_row = param_y / half_height * half_height + 1;
  long const start_col = param_x / half_width * half_width + 1;
  long const end_row = start_row + half_height - 1;
  long const end_col = start_col + half_width - 1;
  long xpos = 0;

  ENTER(("light_room", "%d, %d", param_y, param_x));

  lr__find_light(start_row, start_col, end_row, end_col);

  for (long y = start_row; y <= end_row; y++) {
    chtype floor_str[82] = {0};
    long floor_str_len = 0;
    long const ypos = y;
    for (long x = start_col; x <= end_col; x++) {
      if (cave[y][x].is_permanently_lit || cave[y][x].fm) {
        if (floor_str_len == 0)
          xpos = x;
        floor_str[floor_str_len++] = loc_symbol(y, x);
      } else {
        if (floor_str_len > 0) {
          floor_str[floor_str_len] = 0;
          print_chstr(floor_str, ypos, xpos);
          floor_str[0] = 0;
          floor_str_len = 0;
        }
      }
    }
    if (floor_str_len > 0) {
      floor_str[floor_str_len] = 0;
      print_chstr(floor_str, ypos, xpos);
    }
  }

  LEAVE("light_room", "");
}
