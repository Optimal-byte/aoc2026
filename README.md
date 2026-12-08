# aoc2026
(Somewhat) Optimal Solutions for Advent of Code 2026.

The aim is to create a function which solves an advent of code problem as fast as possible. I am mainly doing this for fun since most of the earlier days are too simple to be enjoyable. I set myself some rules to keep the spirit of the challenge while not restricting myself too much.

### Rules
1. Each day has a dedicated "solve" function which takes a string slice as an input and outputs a tuple containing the answers to both part 1 and 2 in either number or string form.
2. The time given for a day is the average time this function takes to execute and return the result. This means the time taken to parse the input is included and must also be optimised.
3. The string slice that is passed to the function must be the unmodified puzzle input from the advent of code website. This is important since the puzzle inputs always contain a trailing newline and line breaks are a single byte (0x0a). If you happen to use Windows, it adds the 0x0d (CR) byte to every line break when you copy and paste text which is kind of annoying. All my solutions will assume the puzzle input is unmodified.
4. The solve function should work for any puzzle input. Obviously I can't verify this but I will try my best.
5. However, the previous rule doesn't prevent me from making "reasonable" assumptions about what inputs should look like. For example, if the my input is a list of 3 digit numbers, each on a different line, I can assume that all puzzle inputs are of this form. This means I don't have to check for newlines as each line is the same length.
6. Sometimes there exists algorithms which are not technically correct for a given problem, but return the correct answer for all puzzle inputs. This may be because the puzzle inputs were constucted to be "kind". An example was last year's problem 12 which was an NP complete problem. The solution was trivial since you could just sum the areas of the tiles and compare, which works for all inputs, though not for the general problem. Obviously, using this is allowed since otherwise some days would be impossible.
7. The solve function is not allowed to modify a global state in such a way that the global state is different between successive calls to the function. This means I am not allowed to cache solutions (or sub-problems) in a global state since that would defeat the point of averaging the function's runtime.    
8. I am allowed to use global state as long as any recoverable information doesn't persist between successive calls of the solve function. This allows me to use a threadpool when I need to.
9. I am not going to use any external dependecies outside of the rust standard library. All dependencies are written by me. This makes thing more interesting since depending on a graph or pathfinding library doesn't improve my understanding of the underlying algorithms.
10. I will not use any LLM tools for the same reason.
11. The project should be cross platform. I will not be diving into architecture specific intrinsic functions. This is why this project uses nightly rust's portable simd module.


### Optimisation Process
Optimising a solution is a combination of optimising the underlying algorithm and then optimising it's execution (such as using SIMD or multithreading).

### Hardware
I'm mainly writing this on my personal laptop. The performance of some days may heavily depend on simd or number of threads. The given times are measured on my machine so comparing them with anything else is like comparing apples to oranges. According to rustc, my cpu arch is Zen 5 (x86-64) which supports avx512 allowing some vectorised operations on up to 512 bit registers. Utilising the full 512 bits in my code does result in measureable speed-ups in some cases although obviously it would have no effect on a cpu which does not support this. The code can still compile for those cpus as rust will simply split the operation into smaller parts.

## Solution Details
Often, comments are a rare thing in my code so I will attempt to explain the algorithm and techniques for every solution.

#### Summary
Solution | Time
 --- | ---
[Day 1](/src/solutions/day_1.rs)| 1.3538 µs
[Day 2](/src/solutions/day_2.rs)| 438.73 ns
[Day 3](/src/solutions/day_3.rs)| 111.17 µs
[Day 4](/src/solutions/day_4.rs)| 36.652 µs
[Day 5](/src/solutions/day_5.rs)| 90.514 µs
[Day 6](/src/solutions/day_6.rs)| 11.511 µs
[Day 7](/src/solutions/day_7.rs)| 631.04 µs
[Day 8](/src/solutions/day_8.rs)| 180.85 ns
[Day 9](/src/solutions/day_9.rs)| N/A
[Day 10](/src/solutions/day_10.rs)| N/A
[Day 11](/src/solutions/day_11.rs)| N/A
[Day 12](/src/solutions/day_12.rs)| N/A

### Day 1
Since all numbers in the input are 3 digits long and seperated by newlines, this makes it very easy to vectorise parsing the input into integers. Then I simply have a frequency counting array of length 1000 which records how many times a given number appears. Then I iterate through it keeping track of the three most common and least common numbers in two small arrays. Then, they are multiplied to get the part 1 and 2 solutions.

Time: 1.3538 µs

### Day 2
Nothing too interesting. I keep track of how far along the cycle the robot is and add six if the difference to the next one is less than 1. For part 2, the solution is almost instantaneous. The optimal ordering is always of the form: all r, all v, all b, all g, all y, all o. Within a group of a letter, all the distances are 6. Stepping down to the next group is 5. If a colour is skipped (not at the end), the jump to the one after decreases by 1. So the distance is 6 * len - ("number of step downs" + "number of skipped colours"). If a colour is skipped (not at the end), then step downs decrease by 1 and skips increases by 1. This cancels out so a skipped colour in the middle has no effect on the total of stepdowns + skips. Taking skips=0, you can observe that stepdowns + skips = the index of the last appearing colour. For example, if o is present then the value is 5. Adding a bitmap to the part 1 loop and then calling leading 0s on it to find the last colour position means we can calculate part 2 in one line:

prog.len() * 6 - (7 - bmp.leading_zeros()) where bmp is 8 bits. 

Time: 438.73 ns

### Day 3
The basic idea for this day it to iterate through pairs of points. Converting the grid into rows of x offsets provides a small speed up so we can avoid repeatedly checking empty grid spaces. This part is nicely vectoriseable with simd. For a given first point, we only check for the second point in the quadrant below and to the right of it to avoid double counting squares. For any pair of points, there are two possible squares. I also only check the square "going down" from a pair of points to avoid double counting again. Since we only need to count the number of squares, multithreading is very simple since we don't have to synchronise anything. Also, we skip squares which we know won't fit with some bounds on the row loop and skip checking some of the rightmost squares on a row as soon as a bounds check fails. Part 1 and part 2 are done at the same time since part 1 is only a special case of part 2.

Time: 111.17 µs


### Day 4

For a given barcode we have to iterate up in length checking if we can make instructions that fit. We can just compare all the chunks of the barcode of that size and if they match up, then that length works. We have to handle ? carefully though since it can only take 1 value so simply treating it like a wildcard is not enough. We can iterate up through the code in steps of the size we are trying and when we encounter the first non ? character we store that and then compare subsequent charcters with that until we reach the end. If at anything doesn't match up, we can break out of the loop early. This works nicely for part 1 but it is slow for part 2. However, implementing a vectorised algorithm is non-trivial this time.

There is a trick where you can use the wrapping behaviour of simd operations to treat 0 specially. We subtract vector of ? to convert all ? to 0. You keep two vectors lo and hi. The hi vector is 1 more (in all the elements) than the low vector. hi starts filled with 0s and lo starts filled with 255s since $255+1\equiv 0$ (mod 256). 255 in lo means ? and 0 in hi also means ?. So the starting state (hopefully) makes sense. Then when you want to compare a vector v, first subtract ? from it then, set hi = max(hi, v) and lo = min(lo, v - 1) Then we check if low + (vector of ones) == hi. If v differed in any cells to what lo and hi expect then that element would either be lower or higher than some element in lo and hi. But since we take max with hi and min with lo, only one of the lo and hi vectors will change in that element. This will break the equality for one of the elements so low + (vector of ones) == hi will return false.

Obviously, in the case that the vectors match up, lo and hi won't change so the equality holds. But what about "?". In hi = max(hi, v) the ? in hi and v are 0 so their prescence in v doesn't change what hi is. In lo = min(lo, v-1) the ?  are 255 so they also don't change what lo is. This works because 0 is the only number which becomes bigger when you subract 1 (mod 256).

If all of the comparisons succeed, the chunks all match up since lo and hi will replace their ? with the correct numbers as we loop through the vectors we are comparing.

I don't use this strategy for non-vectorised code since you need to keep track of 2 numbers and ends up being slower.

To apply this I have to split up the bar code into chunks of powers of two and then fall back to the scalar algorithm to deal any remainders less than 8.

This allows me to compare large groups of characters up to 64 bytes at once speeding things up a lot. This also has the added benefit of exiting more quickly since you are more likely to find a difference when you are comparing multiple characters at once.

I also pad out the part two input with some ??? so I can avoid dealing with annoying boundary cases with the vector algorithm at the end.

Also vectorised the line splitter which was trivial since I already made the function.

Time: 36.652 µs

### Day 5

This was a simple bfs day. The parsing is quite simple. I just converted the buttons into an enum I defined which are then put into a Vec (list). You can bfs from 0 keeping a "seen" array of 10k bools (faster than a Hashset) to prevent checking the same number twice. Part 1 stops the bfs after three iterations and part 2 goes on until the end.

I just count up the numbers by iterating through the seen array as for some unfathomable reason this is faster than simply adding to a counter in the loop.

Some improvements where adding a large swap lookup table since the swap operation is slow, adding and octal lookup table for the same reason, and converting the division button into multiplication, shifts and addition with a "magic" number.   

Time: 90.514 µs

### Day 6

My first approach naively tried to avoid building the grid. This did work (eventually) but it used way too many bfs passes and was very bad in general.

A much simpler and more efficient approach is to pass through the towers once constructing a grid row by row. This is enough for part one since the middle is always the same but for part two we have to figure out how to transform this grid into the "actual grid".

The transformation is something of the form $q = Mp + c$ where M is a 2x2 matrix and the other letters represent vectors. Using our three known points we can make two simultanenous equations elminating c:

$q_2-q_1 = M(p_2-p_1)$

$q_3-q_1 = M(p_3-p_1)$

We can then solve for the entries of M by contructing another matrix from $p_2-p_1$ and $p_3-p_1$ and inverting it and multiplying
it with the entries from $q_2-q_1$ and $q_3-q_1$. With M we can apply the same trick to cancel out c and work out the "real" position of
tower 2026.

Today input parsing is not vectorised since the lines are of variable length and so are the numbers.

Time: 11.511 µs


### Day 7

Just another "solve 1000 linear equations" day

I tried to make rows simd vectors but didn't do much.


Time: 631.04 µs

### Day 8

Jumping down triangle numbers:

You essentially apply the reverse of the steps to the indices until they fall into the range of the original seed.

To do this you can use the reverse triangle number formula (you can just use quadratic formula to get this) to get the step number and from that you can work out where that index was copied from and repeat.

Since the length is always 16, I can put all the indexes into a single float x16 SIMD vector and compute them all simultaneously.

I use floats since I need the square root operation.


Time: 180.85 ns