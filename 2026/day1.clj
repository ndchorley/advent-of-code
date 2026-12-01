(defn ids-in [file-name]
  (->>
   (read-lines file-name)
   (map
    (fn [id-string]
      (Integer/parseInt id-string)))))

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

(defn top-3-ids-by-count [ids-and-counts]
  (->>
   (into [] ids-and-counts)
   (sort-by the-count)
   (take-last 3)
   (just-the-ids)))

(defn multiply-them [ids]
  (apply * ids))

(let [ids-and-counts
      (->>
       (ids-in "input")
       (count-how-many-times-each-one-appears))

      part-1
      (->>
       ids-and-counts
       (top-3-ids-by-count)
       (multiply-them))]
  part-1)
