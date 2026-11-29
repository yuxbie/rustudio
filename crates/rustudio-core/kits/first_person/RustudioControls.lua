-- rustudio built-in first-person controls and camera
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")
local RunService = game:GetService("RunService")

local player = Players.LocalPlayer
local camera = workspace.CurrentCamera

local yaw, pitch = 0, 0
local MAX_PITCH = math.rad(85)
local SENSITIVITY = 0.003
local STICK_DEADZONE, STICK_LOOK_SPEED = 0.15, 2.5
local stickMove, stickLook = Vector2.zero, Vector2.zero

local function down(key)
	return UserInputService:IsKeyDown(key) and 1 or 0
end

UserInputService.InputChanged:Connect(function(input)
	if input.UserInputType == Enum.UserInputType.MouseMovement then
		yaw = yaw - input.Delta.X * SENSITIVITY
		pitch = math.clamp(pitch - input.Delta.Y * SENSITIVITY, -MAX_PITCH, MAX_PITCH)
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
	end
end)

RunService.RenderStepped:Connect(function(dt)
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	local root = character and character:FindFirstChild("HumanoidRootPart")
	local head = character and character:FindFirstChild("Head")
	if not humanoid or not root or not head then
		return
	end

	camera = workspace.CurrentCamera or camera
	camera.CameraType = Enum.CameraType.Scriptable
	pcall(function()
		UserInputService.MouseBehavior = Enum.MouseBehavior.LockCenter
	end)

	yaw = yaw - stickLook.X * STICK_LOOK_SPEED * dt
	pitch = math.clamp(pitch + stickLook.Y * STICK_LOOK_SPEED * dt, -MAX_PITCH, MAX_PITCH)

	for _, part in character:GetDescendants() do
		if part:IsA("BasePart") then
			part.LocalTransparencyModifier = 1
		end
	end

	humanoid.AutoRotate = false
	local forward = down(Enum.KeyCode.W) - down(Enum.KeyCode.S) + stickMove.Y
	local right = down(Enum.KeyCode.D) - down(Enum.KeyCode.A) + stickMove.X
	local direction = CFrame.Angles(0, yaw, 0):VectorToWorldSpace(Vector3.new(right, 0, -forward))
	if direction.Magnitude > 1 then
		direction = direction.Unit
	end
	humanoid:Move(direction, false)
	humanoid.Jump = UserInputService:IsKeyDown(Enum.KeyCode.Space)
	root.CFrame = CFrame.new(root.Position) * CFrame.Angles(0, yaw, 0)

	camera.CFrame = CFrame.new(head.Position) * CFrame.Angles(0, yaw, 0) * CFrame.Angles(pitch, 0, 0)
end)
