(defn to-int [id-string]
  (Integer/parseInt id-string))

(defn ids-in [file-name]
  (->>
   (read-lines file-name)
   (map to-int)))

(defn increment-count [counts id]
  (if-not (contains? counts id)
    (assoc counts id 1)
    (update counts id inc)))

(defn count-how-many-times-each-one-appears [ids]
  (reduce increment-count {} ids))

(defn the-count [[id count]] count)

(defn the-id [[id count]] id)

(defn just-the-ids [ids-and-counts]
  (map the-id ids-and-counts))

(defn sort-them-by-count [ids-and-counts]
  (->>
   (into [] ids-and-counts)
   (sort-by the-count)))

(defn top-3 [ids]
  (take-last 3 ids))

(defn bottom-3 [ids]
  (take 3 ids))

(defn multiply-them [ids]
  (apply * ids))

(let [ids-sorted
      (->>
       (ids-in "input")
       (count-how-many-times-each-one-appears)
       (sort-them-by-count)
       (just-the-ids))

      part-1
      (->>
       ids-sorted
       (top-3)
       (multiply-them))

      part-2
      (->>
       ids-sorted
       (bottom-3)
       (multiply-them))]

  [part-1 part-2])
