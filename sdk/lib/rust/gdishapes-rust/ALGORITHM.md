# Which pixels an ellipse, arc, chord, pie or round rectangle covers

Every shape is a closed or open path of straight lines and cubic Beziers. The path is flattened to a polyline, and the
polyline is scan-converted three ways: filled, drawn one pixel wide, or drawn with a polygonal pen.

Sources marked (M) were cited from memory, without looking them up. "Measured" means: derived from
the tables `windows11-shapes.txt` (1) and `windows11-shapes-2.txt` (2).
The measurements in tables 1 and 2 were made on Windows 11 build 26300.9457.

## Coordinates
28.4 fixed point (Microsoft WDK, "GDI Data Types: FIX / FXFLOAT" and "Drawing Lines" (M)): 16 units per pixel, pixel centres on
multiples of 16. Measured boxes for a rectangle w x h whose top left pixel is 0,0:
- with a solid pen: 0 .. 16(w-1) (the pen's centre runs through the outermost pixels);
- without a pen: -4 .. 16w-28;
- PS_INSIDEFRAME of width p>=2: 8p .. 16w-8p. If w or h is smaller than p, Windows fills the ellipse of the box 0 .. 16w with the pen.
- Size limit (measured; `LIMIT`): a shape draws nothing when a coordinate lies outside -2^27 .. 2^27-1 or its width or height is 2^27 or more.

## Curve
- One cubic Bezier per quadrant with control distance K = 4(sqrt2-1)/3 of the radius (M. Goldapp, "Approximation of circular arcs
  by cubic polynomials", CAGD 1991 (M); also common textbook knowledge). Measured: the horizontal distance is floor(rx K)+1, the vertical one
  floor(ry K), clockwise also +1. Path order: right, top, left, bottom.
- Part of a quadrant by the angle D: control distance 4/3 tan(D/4) (same source). Here the control points are P + k(C-P), with C the
  intersection of the end tangents and k = 4/3 tan(D/4)/tan(D/2). Measured: rounding C to 1/16 pixel and then P0..P3 fits best.
- Arc ends: the ray is taken from the middle of the given rectangle and divided by the half axes. The quadrant comes from the signs.
  Equal rays give the whole ellipse. A chord closes to the start, a pie through the middle of the box.
- Round rectangle: corner radii min(|ew|,w)/2 and min(|eh|,h)/2 scaled by box size / rectangle size, rounded to 1/16 (measured). ew=0 or eh=0: rectangle.
- No sine or arc tangent is needed: rays are normalised with an integer square root, half angles come from tan(D/2) = sin D/(1+cos D).

## Flattening
Chord error bound h^2/8 max|B''| (D. Filip, R. Magedson, R. Markot, "Surface algorithms using bounds on derivatives", CAGD 1986 (M)) with
adaptive step doubling and halving (S. Lien, M. Shantz, V. Pratt, "Adaptive forward differencing for rendering curves and surfaces",
SIGGRAPH 1987 (M)). At parameter t the step is the largest h = 2^-k with t a multiple of h and h^2/8 max|B''| <= 1/2 pixel, per coordinate (the 1/2 is measured).
B'' is linear, so its maximum is at an end. These steps are the largest dyadic intervals that meet the bound, so the
curve can be walked from either end and gives the same points. Points are rounded to 1/16 (half up).

## Fill
Polygon scan conversion with a half-open centre rule (Foley, van Dam, Feiner, Hughes, "Computer Graphics: Principles and Practice", 1990 (M)):
rows ceil(y0) <= y < ceil(y1), columns from ceil(x left) up to, not including, ceil(x right).

## Pen 0 and 1
Grid intersect (diamond exit) rule (WDK, "Cosmetic Lines" (M)): a pixel is lit when the line leaves its diamond |dx|+|dy| < 1/2. Ties go up
and left. Measured: of the boundary only the right and the bottom corner belong to the diamond; for lines at exactly 45 degrees also the lower edges and
the left corner. The run of an x-major line within one row is solved by division.

## Wide pens
A polygonal pen dragged along the polyline (J. D. Hobby, "Digitized Brush Trajectories", Stanford 1985 (M)): each segment covers the
parallelogram between the two pen vertices farthest from it, each join, on its outer side, the fan of pen vertices between
those of the two segments, each open end half a pen. Everything is filled with the half-open rule and united. Measured:
- Pen vertices lie on half pixels. Width 2: 6 vertices, 3: 8, 4: 12, 5: 16, 6: 16 (regular polygons of diameter w with the vertices rounded to
  1/2 pixel). Width 7 and up (7, 8, 9, 12, 20 and 50 are measured): the circle of diameter w, flattened as above; the farthest vertex is chosen with
  the unrounded polygon, the parallelogram uses the rounded one and the inner vertices of a fan are the unrounded ones, just inside their ties.
- Whether the same call also fills the shape matters, at every width. Without a fill (Arc, or a hollow brush; `fill=0`), the first and last segment of a
  flattened curve take the pen vertex of the curve's end tangent, not their own, and ties go to the left or upper vertex. With a fill (`fill=1`),
  every segment takes its own. The caller says which it is (`filled`).
- A rectangle without round corners gets full square corners.
- Widths 6 up, and every width without a fill: where the path turns back on itself, or is a single point, pixels exactly on the pen's edge stay out.
  Joins do the same for widths 6 up with a fill.

Not measured, so guesses: unfilled chords and pies with any wide pen, unfilled ellipses and round rectangles with wide pens other than 2 and 4; widths 10, 11, 13 to 19 and above 20
except 50. Half a pen has at most 64 vertices, so above a width of about 2000 pixels its corners are flatter than the rest of the algorithm would make them.

## GM_ADVANCED
In this mode the right and bottom edge belong to the shape (`Rect::closed`). With a pen the box is the rectangle itself, without one it is wider by
a quarter of a pixel on every side; a pen of style PS_INSIDEFRAME draws as in the compatible mode. All 43 measured shapes come out exactly.

## Fill and pen together
The fill leaves out every pixel a wide pen covers, so a mode like R2_XORPEN shows no brush under the pen. Windows 11 draws 7,887 pixels twice
in the tables' 2,907 filled shapes with a wide pen (at most 87 in one; which ones was not measured); here there are none. A pen of width 0 or 1 is drawn over the
fill, which reaches under it, as on Windows; around a rectangle (corners without a width or height) the fill leaves it out too. Windows draws
parts of some thin outlines twice, all but the ends of an ellipse one pixel wide or high (198 pixels of 200), so with R2_XORPEN they disappear.
Here each pixel comes once.

## Speed
Every curve piece lies in one quadrant, so it is monotone in y. Each piece keeps a cursor that moves down with the rows. Runs are merged before
they are handed out, so no pixel comes twice.
- `rows`: only these rows are visited. The first segment of each piece is found by halving [0,1] toward the row until the interval is flat. That is
  the same dyadic interval that walking from the end would reach, so the rows look as in the whole drawing and skipped rows cost nothing.
- A row costs the segments near it. After 16 segments of one piece the rest is taken in larger dyadic blocks: a block is skipped when its box, widened by
  the pen, misses the row or is covered already. For wide pens a long stretch is covered at once before: where the row cuts the pen's diameter at both ends
  of a stretch, it does so at every point between, and what the segments and joins cover there has no gap. `an/same.rs` compares this with the
  plain walk.
- Pens above `MAX_PEN` = 16384 are drawn 16384 wide. This is a bound on time, not Windows' rule. A row then costs about 0.1 ms at most (0.13 ms measured, setup included),
  for any shape up to the size limit.
- `recent.rs` keeps the runs of the last 16 passes (brush or pen) over shapes up to 256 x 256 with pens up to 64, if there are at most 256 different runs (one that
  goes on in the rows below counts once). A shape that
  comes again, anywhere, is copied from there: 0.13 us instead of 15 for a 20 pixel round rectangle with pen 5 on the host. It takes 32 KB.

## What still differs from the tables
- Pen 1, arcs: 1/16 pixel in one control point; in all but one of these pieces moving one coordinate by one unit gives Windows' picture. The unrounded
  values show no common rule (.40 and .95 both have to go up), so Windows' arithmetic is probably less exact somewhere.
  The exception is an arc end 2/16 pixel past the top, where one pixel is misplaced.
- No pen, 1000 x 701: two pixels, a flattened point exactly between two 1/16 steps.
- Wide pens: single pixels, mostly pixel centres exactly on the edge of the pen, in ellipses up to 4 pixels wide or high, and in arcs of
  8 x 8, 9 x 9 and 21 x 21, where the choice of the pen vertex near an end is not understood.
- PS_INSIDEFRAME of width 2 and 4 on arcs, chords and pies: up to 4 pixels in a quarter to a half of the shapes, often where an arc ends at the top or the left.
  Pen 20 on arcs: up to 8. Both not understood.

## Tried and rejected
- Midpoint ellipse (Bresenham/Pitteway): symmetric; Windows' pictures are not. Uniform Bezier steps: wrong vertices from about 30 pixels.
- Tolerance other than 1/2 pixel for wide pens: worse. True circle as the pen: 350 to 1300 differing pixels per width instead of 0 to 15.
- Union of the whole pen at both ends of each segment: right for width 5, one to four pixels too many per shape for 2, 4 and 8.
- Both sides of every join and a whole pen at open ends: a few pixels on ties too many. The end tangent by width instead of by fill: fits the first table only.
- One pen vertex per path point (no join fan): misses pixels at every width.
- Table-driven sine with linear interpolation for the arc ends, floor/ceil/truncated control points: worse than exact values rounded to nearest.
