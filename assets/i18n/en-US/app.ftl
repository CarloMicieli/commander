# Menu of the top bar
menu-open = Menu
menu-export = Export the layout…
menu-import = Import a layout…
menu-about = About Commander
menu-quit = Quit

# About dialog
about-title = About Commander
about-description = Control model railways through Digital Command Control (DCC)
about-version = Version
about-author = Author
about-license = Licence
about-repository = Repository
about-drawings = Train drawings
about-close = Close

# Track panel
panel-fit = Fit
panel-no-name = no name
panel-signal = Signal { $name }: { $state }
panel-state-clear = clear
panel-state-closed = straight
panel-state-stop = stop
panel-state-thrown = diverging
panel-state-unknown = unknown position
panel-state-waiting = waiting for the station
panel-turnout = Turnout { $name }: { $state }
panel-zoom-in = Zoom in
panel-zoom-out = Zoom out

# Editor
editor-address = Address
editor-copy = Copy
editor-delete = Delete
editor-empty = Drag a piece here from the list on the left
editor-erase = Erase
editor-error-address = The address is a number from 1 to 2044
editor-error-name = Write from 1 to 64 characters
editor-group-scenery = Scenery
editor-group-signals = Signals
editor-group-track = Track
editor-group-turnouts = Turnouts
editor-inverted = Swap the two outputs
editor-issues = Left to finish: { $count }
editor-issues-none = Nothing: the layout is complete
editor-label-text = Station
editor-layout = Layout
editor-length = Length: { $count }
editor-longer = Longer
editor-name = Name
editor-nothing-selected = Select a piece to change its settings
editor-redo = Redo
editor-refused-no-track = It goes on a straight track
editor-refused-place = There is no space here
editor-refused-same = The same track is already here
editor-select = Select
editor-shorter = Shorter
editor-style-black = Black sign
editor-style-blue = Blue sign
editor-style-plain = Text only
editor-test = Test on the layout
editor-test-clear = Clear
editor-test-closed = Straight
editor-test-no-address = Write the address first
editor-test-stop = Stop
editor-test-thrown = Diverging
editor-text = Text
editor-turn = Turn
editor-undo = Undo

# Pieces of the layout
piece-block = Block
piece-buffer-stop = Buffer stop
piece-crossing = Crossing
piece-curve = Curve
piece-double-slip = Double slip
piece-label = Text
piece-platform = Platform
piece-signal-distant = Distant signal
piece-signal-main = Main signal
piece-signal-main-right = Main signal, right side
piece-signal-shunting = Shunting signal
piece-station-black = Station sign, black
piece-station-blue = Station sign, blue
piece-straight = Straight
piece-tight-curve = Tight curve
piece-turnout-left = Left turnout
piece-turnout-right = Right turnout
piece-turnout-wye = Y turnout

# What is left to finish in the layout
issue-block-off-track = not entirely on a straight track
issue-duplicate-address = address { $address } is used twice
issue-missing-address = no address
issue-open-track = the track ends here
issue-signal-off-track = not on a track
issue-unknown-reference = not known on this computer

# Kinds of rolling stock
vehicle-auto-transport-cars = Car transporter
vehicle-baggage-car = Baggage car
vehicle-brake-wagon = Brake van
vehicle-buffet-car = Buffet car
vehicle-closed-cargo-vehicle = Closed wagon
vehicle-combine-car = Passenger and baggage car
vehicle-compartment-coach = Compartment coach
vehicle-container-cars = Container wagon
vehicle-covered-freight-cars = Covered wagon
vehicle-deep-well-flat-cars = Well wagon
vehicle-diesel-locomotive = Diesel locomotive
vehicle-dining-car = Dining car
vehicle-dome-car = Dome car
vehicle-double-decker = Double-deck coach
vehicle-driving-trailer = Driving trailer
vehicle-dump-cars = Dump wagon
vehicle-electric-locomotive = Electric locomotive
vehicle-electric-multiple-unit = Electric multiple unit
vehicle-flat-wagon = Flat wagon
vehicle-freight-car = Goods wagon
vehicle-generic-vehicle = Vehicle
vehicle-gondola = Open wagon
vehicle-heavy-goods-wagons = Heavy goods wagon
vehicle-high-speed-train = High-speed train
vehicle-hinged-cover-wagons = Hinged cover wagon
vehicle-hopper-wagon = Hopper wagon
vehicle-locomotive = Locomotive
vehicle-lounge = Lounge car
vehicle-open-coach = Open coach
vehicle-passenger-car = Coach
vehicle-power-car = Power car
vehicle-railcar = Railcar
vehicle-railway-post-office = Mail car
vehicle-refrigerator-cars = Refrigerated wagon
vehicle-silo-container-cars = Silo wagon
vehicle-sleeperette = Couchette car
vehicle-sleeping-car = Sleeping car
vehicle-slide-tarpaulin-wagon = Sliding tarpaulin wagon
vehicle-sliding-wall-boxcars = Sliding wall wagon
vehicle-special-transport = Special transport wagon
vehicle-stake-wagons = Stake wagon
vehicle-steam-locomotive = Steam locomotive
vehicle-swing-roof-wagon = Swing roof wagon
vehicle-tank-cars = Tank wagon
vehicle-telescope-hood-wagons = Telescopic hood wagon
vehicle-trailer-baggage-car = Trailer with baggage space
vehicle-trailer-car = Trailer
vehicle-train-set = Train set

# Modes and command station
mode-build = Build
mode-drive = Drive
loading = Loading the layout…
layout-new-name = My layout
drive-no-layout = There is no layout yet
drive-build = Draw the layout
station-connect = Connect to the simulator
station-connected = Simulator connected
station-disconnect = Stop all trains and disconnect
station-disconnected = Simulator not connected
stop-all = Stop all
stop-all-keys = Esc

# Messages above the panel
banner-connect = Connect
banner-dismiss = Close
banner-release = Release
banner-stopped = All trains are stopped
banner-try-again = Try again
problem-address-in-use = Another locomotive has this address: the change is not saved
problem-command-not-sent = The command did not reach the station
problem-edit-refused = There is no space for the piece
problem-export-failed = The file was not written
problem-import-access = The file cannot be read
problem-import-damaged = The file is damaged, or it is not a Commander layout
problem-import-invalid = The file has a layout that is not valid
problem-import-version = A newer version of Commander made the file
problem-layout-damaged = The saved layout is damaged. It is now in the file layout-damaged.railway
problem-no-address = It has no address: write it in the Build mode
problem-not-connected = The station is not connected
problem-not-saved = The last changes are not saved
problem-signal-not-confirmed = The signal { $name } did not answer
problem-station-lost = The connection to the station is lost
problem-stop-not-sent = The stop did not reach the station: cut the power of the track
problem-turnout-not-confirmed = The turnout { $name } did not answer

# Layout files
files-export = Export the layout
files-import = Import a layout
files-type = Commander layout
import-cancel = Cancel
import-confirm = Replace
import-replaces = The file replaces the current layout. Export it first if you want to keep it.
import-title = Replace the layout?

# Trains
train-add = Add a train
train-add-first = Add the first train
train-edit = Change
train-forward = Forward
train-functions = Functions
train-lights = Lights
train-none = No trains
train-none-hint = Add a train to drive it
train-requested = Requested: { $speed } km/h
train-reverse = Reverse
train-slider = Speed
train-speed = { $speed } km/h
train-stop = Stop

# Form of a train
form-address = Address
form-cancel = Cancel
form-cars = Cars
form-error-address = The address is a number from 1 to 10239
form-error-address-in-use = Another train has this address
form-error-name = Write a name of 1 to 64 characters
form-error-top-speed = The top speed is a number above 0
form-locomotives = Locomotives
form-name = Name
form-nothing-found = Nothing has this name
form-remove = Remove the train
form-remove-cancel = Keep it
form-remove-car = Remove the last car
form-remove-confirm = Yes, remove it
form-remove-question = Remove this train from the list?
form-save = Save
form-search = Search
form-title-edit = Change the train
form-title-new = New train
form-top-speed = Top speed (km/h)
