# Objectives:

How structs map to memory

How arrays map to cache lines

How ordering of fields affects performance

How access patterns interact with CPU prefetchers

Pointer chasing cost

Understand how the physical arrangement of data in memory affects performance in database-like workloads.


# Observations
```
Time taken for row scan: 110
Time taken for row scan: 108
Time taken for row scan: 114
Time taken for row scan: 108
Time taken for row scan: 108
Time taken for row scan: 105
Time taken for row scan: 110
Time taken for row scan: 109
Time taken for row scan: 107
Time taken for row scan: 109
Total time taken for row scan: 1088
Average taken for row scan: 108
Time taken for column scan: 87
Time taken for column scan: 87
Time taken for column scan: 87
Time taken for column scan: 87
Time taken for column scan: 86
Time taken for column scan: 87
Time taken for column scan: 87
Time taken for column scan: 86
Time taken for column scan: 87
Time taken for column scan: 87
Total time taken for column scan: 868
Average taken for column scan: 86

Time taken for row scan: 80
Time taken for row scan: 79
Time taken for row scan: 78
Time taken for row scan: 87
Time taken for row scan: 90
Time taken for row scan: 78
Time taken for row scan: 80
Time taken for row scan: 82
Time taken for row scan: 78
Time taken for row scan: 88
Total time taken for row scan: 820
Average taken for row scan: 82
Time taken for column scan: 76
Time taken for column scan: 75
Time taken for column scan: 75
Time taken for column scan: 77
Time taken for column scan: 75
Time taken for column scan: 76
Time taken for column scan: 75
Time taken for column scan: 75
Time taken for column scan: 75
Time taken for column scan: 75
Total time taken for column scan: 754
Average taken for column scan: 75
```