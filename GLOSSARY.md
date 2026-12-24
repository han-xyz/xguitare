# xguitare

A live guitar amp and effects rack. One guitar in, stereo out, as little delay as the hardware allows.

## Language

**Rack**:
The ordered list of Modules a signal passes through, from guitar input to stereo output.
_Avoid_: chain, pipeline, graph, signal path

**Module**:
One sound-shaping unit in a Rack with a fixed set of Parameters: gate, compressor, gain, drive, fuzz, amp, preamp, tonestack, cabinet, delay, chorus, flanger, reverb.
_Avoid_: effect, plugin, node, block, stomp

**Parameter**:
A named control of a Module with a defined range and unit. `param` is the accepted short form in code and in the Control API (`<module>.<param>`, `params`).
_Avoid_: knob, setting, control

**Preset**:
A named, saved Rack: its Module order and every Parameter value.
_Avoid_: patch, scene, tone, program

**Bank**:
An ordered collection of Presets; a Preset's position in it is its MIDI program number.
_Avoid_: set list, library, collection

**Cabinet IR**:
An impulse response audio file that the cabinet Module convolves the signal with, named in a Preset by its path under the IR directory (or the Bank directory).
_Avoid_: cab sim, speaker model, IR file

**Amp model**:
One entry of the `amp` Module's table: the circuit facts of one amplifier family (gain stages, tone stack, power amp) and its measured output trim table, chosen by the `model` Parameter.
_Avoid_: amp sim, profile, capture, voice

**Output trim**:
The level correction in dB at the `amp` Module's output, read from the Amp model's table by `gain` and `master`, that matches its loudness to `tweed`'s; unrelated to trimming an Item, which moves its edges.
_Avoid_: makeup gain, level match

**IR directory**:
The directory a Preset's Cabinet IR names are looked up in; the Bank directory unless the config names another.
_Avoid_: IR library, IR folder, cab folder

**Engine**:
The real-time part that runs one Rack on the audio thread.
_Avoid_: core, backend, processor, DSP thread

**Daemon**:
The long-running process that owns the Engine, the audio client and the Control API.
_Avoid_: server, service, host

**Control API**:
The protocol a client (the CLI, `xguitare-gui`, or a script) uses to inspect and change the Daemon's Preset and Parameters.
_Avoid_: RPC, IPC, socket API, remote

**Revision**:
A counter the Daemon increments on every change to the live Rack or the Bank, so a client knows when to refresh.
_Avoid_: version, generation, sequence number

**Program**:
A Preset's position in the Bank, the number a MIDI program change or a digit key selects.
_Avoid_: slot, index

**Tuner**:
The pitch readout of the dry input: the nearest note, how far from it in cents, and the frequency. It is not a Module and belongs to no Preset.
_Avoid_: pitch detector, tuner module, tuner effect

**Mute**:
The Daemon state in which the Rack output is silent while the input is still analysed, for tuning.
_Avoid_: bypass, standby, kill switch

**Bypass**:
A Module's switched-off state: a bypassed Module passes its input through unchanged and keeps its Parameters. Saved in the Preset.
_Avoid_: disabled, off, muted (for a Module)

**Project**:
A saved recording session: its Tracks, their Items, tempo and loop, kept in one folder with its audio files. With no Project open the Daemon runs one Rack as before.
_Avoid_: session, song, document

**Track**:
One lane of a Project with its own Rack, its own input and its own Items; what you record onto and mix.
_Avoid_: channel, lane, strip

**Item**:
A stretch of audio placed on a Track's timeline at a position; it plays one of its Takes, to the Take's end or for its own length. Where Items overlap on a Track, the one on top (the newest, or the one moved or pasted last) is heard and the ones under it are not.
_Avoid_: clip, region, segment. In the mixer, "clip" means only a meter's flag that the level reached 0 dBFS, never an Item.

**Take**:
One recording of a passage: an audio file of the dry input. An Item holds one or more Takes, one of them active.
_Avoid_: recording, file, pass

**Bus**:
A mixing lane of a Project with its own Rack but no input and no Items; it carries what Tracks send to it, such as a shared reverb.
_Avoid_: return, aux, group, FX track

**Send**:
How much of one Track's sound goes to one Bus, taken after the Track's volume (post-fader) or before it (pre-fader).
_Avoid_: aux send, route, feed

**Master**:
The last stage of a Project: every Track and Bus sums into it, it has its own Rack and volume, and its output is what you hear and what a Render writes.
_Avoid_: main, output bus, mix bus

**Render**:
An offline pass that plays a Project, or its loop region, through Master into an audio file.
_Avoid_: export, bounce, mixdown

**Metronome**:
The beat you play along to, with the first beat of each bar accented; on its own it keeps its own tempo and meter, and with a Project open it follows the Project's tempo and meter and counts in before Recording.
_Avoid_: click track, beat, timer
