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

(Not optimised yet)

Time: 445.90 µs