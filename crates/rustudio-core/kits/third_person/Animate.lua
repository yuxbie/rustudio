-- rustudio built-in procedural character animation (R6 and R15, no animation assets)
local RunService = game:GetService("RunService")

local character = script.Parent
local humanoid = character:WaitForChild("Humanoid")
local root = character:WaitForChild("HumanoidRootPart")

local function joint(...)
	for _, name in { ... } do
		for _, d in character:GetDescendants() do
			if (d:IsA("Motor6D") or d:IsA("AnimationConstraint")) and d.Name == name then
				return d
			end
		end
	end
	return nil
end

local isR6 = joint("Right Shoulder") ~= nil
-- { motor, side (right 1, left -1), walk phase sign, is arm }
local limbs = {
	{ joint("Right Shoulder", "RightShoulder"), 1, 1, true },
	{ joint("Left Shoulder", "LeftShoulder"), -1, -1, true },
	{ joint("Right Hip", "RightHip"), 1, -1, false },
	{ joint("Left Hip", "LeftHip"), -1, 1, false },
}

-- forward: positive swings the limb forward. R6 joint frames are mirrored left/right.
local function swing(motor, side, forward)
	if not motor then
		return
	end
	if isR6 then
		motor.Transform = CFrame.Angles(0, 0, side * forward)
	else
		motor.Transform = CFrame.Angles(forward, 0, 0)
	end
end

local phase = 0
local last = root.Position
local amount = 0

RunService.Heartbeat:Connect(function(dt)
	if humanoid.Health <= 0 or dt <= 0 then
		return
	end
	local position = root.Position
	local delta = position - last
	last = position
	local speed = Vector3.new(delta.X, 0, delta.Z).Magnitude / dt

	local state = humanoid:GetState()
	local airborne = state == Enum.HumanoidStateType.Freefall or state == Enum.HumanoidStateType.Jumping
	local target = airborne and 0 or math.clamp(speed / 16, 0, 1.2)
	amount = amount + (target - amount) * math.min(1, dt * 12)
	phase = phase + dt * (4 + speed * 0.5)

	for _, limb in limbs do
		local motor, side, sign, isArm = limb[1], limb[2], limb[3], limb[4]
		local forward
		if airborne then
			forward = isArm and 0.8 or 0.3 * side
		else
			forward = math.sin(phase) * 0.9 * amount * sign
		end
		swing(motor, side, forward)
	end
end)
