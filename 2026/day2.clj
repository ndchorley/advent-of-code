(defn prepend-red-waypoint [program]
  (->>
   (concat [\r] program)
   (into [])))

(defn as-vector [program]
  (->>
   (.toCharArray program)
   (into [])))

(defn read-program [file-name]
  (->>
   (read-lines file-name)
   (first)
   (as-vector)))

(defn pair-each-waypoint-with-the-next [program]
  (partition 2 1 program))

(defn distances-from-current [] (range))

(defn pair-with-distances-from-current [waypoints]
  (->>
   (interleave (distances-from-current) waypoints)
   (partition 2 2)))

(defn repeat-the-pattern-of-colours []
  (cycle [\r \o \y \g \b \v]))

(defn go-through-them-until-starting-at [current colours]
  (drop-while
   (fn [colour] (not= colour current))
   colours))

(defn just-the-distance [[distance colour]] distance)

(defn get-the-distance-to [next distance-colour-pairs]
  (->>
   distance-colour-pairs
   (drop-while (fn [[distance colour]] (not= colour next)))
   (first)
   (just-the-distance)))

(defn add-6-if-the-distance-is-0-as-current-and-next-are-the-same-colour
  [distance]

  (if (= distance 0) (+ 6 distance)
      distance))

(defn distance-between-waypoints [[current next]]
  (->>
   (repeat-the-pattern-of-colours)
   (go-through-them-until-starting-at current)
   (pair-with-distances-from-current)
   (get-the-distance-to next)
   (add-6-if-the-distance-is-0-as-current-and-next-are-the-same-colour)))

(defn find-the-distance-between-waypoints-in-each-pair [pairs]
  (map distance-between-waypoints pairs))

(->>
 (read-program "input")
 (prepend-red-waypoint)
 (pair-each-waypoint-with-the-next)
 (find-the-distance-between-waypoints-in-each-pair)
 (total))
