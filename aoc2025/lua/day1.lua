local function split(str, sep)
    sep = sep or "%s"  -- default: split on whitespace
    local parts = {}
    for part in str:gmatch("([^" .. sep .. "]+)") do
        table.insert(parts, part)
    end
    return parts
end

---@type string
local input = io.open("day1.txt", "r"):read("a")
local rotations = split(input, "\n")

function part1()
    local lock = 50
    local zero_count = 0
    for _, rot in ipairs(rotations) do
        local direction = rot:sub(1, 1)
        local amount = tonumber(rot:sub(2, -1))
        if direction == "L" then
            lock = (lock - amount) % 100
        elseif direction == "R" then
            lock = (lock + amount) % 100
        end

        if lock == 0 then
            zero_count = zero_count + 1
        end
    end
    return zero_count
end

function part2()
    local lock = 50
    local zero_count = 0
    for _, rot in ipairs(rotations) do
        local direction = rot:sub(1, 1)
        local amount = tonumber(rot:sub(2, -1))
        if direction == "L" then
            zero_count = zero_count + math.abs((lock - amount) // 100)
            lock = (lock - amount) % 100
        elseif direction == "R" then
            zero_count = zero_count + math.abs((lock + amount) // 100)
            lock = (lock + amount) % 100
        end
    end
    return zero_count
end

function test()
    assert(part2("L100") == 1)
    assert(part2("L100\nR100\nL100") == 3)
    assert(part2("L50\nL50") == 1)
    assert(part2("L3") == 0)
    assert(part2("R3") == 0)
    assert(part2("L3\nL2\nL4") == 0)
    assert(part2("L0") == 0)
    assert(part2("R99") == 1)
end

test()

