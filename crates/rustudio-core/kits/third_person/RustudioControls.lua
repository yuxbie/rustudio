-- rustudio built-in third-person controls and camera (Capsule Test / default kit)
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")
local RunService = game:GetService("RunService")

local player = Players.LocalPlayer
local camera = workspace.CurrentCamera

local yaw, pitch, distance = 0, math.rad(-15), 12
local MIN_DISTANCE, MAX_DISTANCE = 2, 40
local MIN_PITCH, MAX_PITCH = math.rad(-80), math.rad(50)
local SENSITIVITY = 0.005
local rotating = false
local stickMove, stickLook = Vector2.zero, Vector2.zero
local STICK_DEADZONE, STICK_LOOK_SPEED = 0.15, 2.5

local function down(key)
	return UserInputService:IsKeyDown(key) and 1 or 0
end

UserInputService.InputBegan:Connect(function(input)
	if input.UserInputType == Enum.UserInputType.MouseButton2 then
		rotating = true
	end
end)

UserInputService.InputEnded:Connect(function(input)
	if input.UserInputType == Enum.UserInputType.MouseButton2 then
		rotating = false
	end
end)

UserInputService.InputChanged:Connect(function(input)
	if input.UserInputType == Enum.UserInputType.MouseMovement and rotating then
		yaw = yaw - input.Delta.X * SENSITIVITY
		pitch = math.clamp(pitch - input.Delta.Y * SENSITIVITY, MIN_PITCH, MAX_PITCH)
	elseif input.UserInputType == Enum.UserInputType.Gamepad1 then
		local stick = Vector2.new(input.Position.X, input.Position.Y)
		if stick.Magnitude < STICK_DEADZONE then
			stick = Vector2.zero
		end
		if input.KeyCode == Enum.KeyCode.Thumbstick1 then
			stickMove = stick
		elseif input.KeyCode == Enum.KeyCode.Thumbstick2 then
			stickLook = stick
		end
	elseif input.UserInputType == Enum.UserInputType.MouseWheel then
		distance = math.clamp(distance - input.Position.Z * 2, MIN_DISTANCE, MAX_DISTANCE)
	end
end)

local function padJump()
	local ok, pressed = pcall(function()
		return UserInputService:IsGamepadButtonDown(Enum.UserInputType.Gamepad1, Enum.KeyCode.ButtonA)
	end)
	return ok and pressed
end

local rayParams = RaycastParams.new()
rayParams.FilterType = Enum.RaycastFilterType.Exclude

RunService.RenderStepped:Connect(function(dt)
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	local root = character and character:FindFirstChild("HumanoidRootPart")
	if not humanoid or not root then
		return
	end

	camera = workspace.CurrentCamera or camera
	camera.CameraType = Enum.CameraType.Scriptable

	yaw = yaw - stickLook.X * STICK_LOOK_SPEED * dt
	pitch = math.clamp(pitch + stickLook.Y * STICK_LOOK_SPEED * dt, MIN_PITCH, MAX_PITCH)

	local forward = down(Enum.KeyCode.W) - down(Enum.KeyCode.S) + stickMove.Y
	local right = down(Enum.KeyCode.D) - down(Enum.KeyCode.A) + stickMove.X
	local direction = CFrame.Angles(0, yaw, 0):VectorToWorldSpace(Vector3.new(right, 0, -forward))
	if direction.Magnitude > 1 then
		direction = direction.Unit
	end
	humanoid:Move(direction, false)
	humanoid.Jump = UserInputService:IsKeyDown(Enum.KeyCode.Space) or padJump()

	local focus = root.Position + Vector3.new(0, 2, 0)
	local rotation = CFrame.Angles(0, yaw, 0) * CFrame.Angles(pitch, 0, 0)
	local offset = rotation:VectorToWorldSpace(Vector3.new(0, 0, distance))
	rayParams.FilterDescendantsInstances = { character }
	local hit = workspace:Raycast(focus, offset, rayParams)
	if hit then
		offset = (hit.Position - focus) * 0.9
	end
	camera.CFrame = CFrame.lookAt(focus + offset, focus)
end)
