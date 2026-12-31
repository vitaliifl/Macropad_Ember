import json
K='keyboards/drukariam/macropad9/'
leds=[]
order=[(0,0),(0,1),(0,2),(1,2),(1,1),(1,0),(2,0),(2,1),(2,2)]
for r,c in order: leds.append({"matrix":[r,c],"x":40+c*72,"y":28+r*17,"flags":4})
import math
for i in range(6):
    a=math.radians(90+60*i); leds.append({"x":round(170+26*math.cos(a)),"y":round(10+8*math.sin(a)),"flags":2})
anim={k:True for k in "breathing cycle_all cycle_left_right cycle_up_down rainbow_moving_chevron cycle_out_in cycle_pinwheel cycle_spiral hue_breathing hue_pendulum hue_wave solid_reactive_simple solid_reactive solid_reactive_wide splash multisplash solid_splash".split()}
kb={"manufacturer":"Drukariam","keyboard_name":"Macropad Ember","maintainer":"drukariam","processor":"RP2040","bootloader":"rp2040","board":"GENERIC_RP_RP2040",
"features":{"bootmagic":True,"extrakey":True,"mousekey":True,"nkro":False,"encoder":True,"oled":True,"rgb_matrix":True},
"matrix_pins":{"direct":[["GP2","GP3","GP4"],["GP5","GP6","GP7"],["GP8","GP9","GP10"],["GP13",None,None]]},
"encoder":{"rotary":[{"pin_a":"GP11","pin_b":"GP12","resolution":4}]},
"ws2812":{"pin":"GP22","driver":"vendor"},
"rgb_matrix":{"driver":"custom","max_brightness":255,"sleep":True,"center_point":[112,45],"default":{"animation":"cycle_left_right","val":255,"speed":60},"animations":anim,"layout":leds},
"usb":{"vid":"0xFEED","pid":"0x3909","device_version":"1.6.0"},
"layouts":{"LAYOUT":{"layout":[{"label":"ENC","matrix":[3,0],"x":2,"y":0}]+[{"matrix":[r,c],"x":c,"y":r+1.25} for r in range(3) for c in range(3)]}}}
json.dump(kb,open(K+'keyboard.json','w'),indent=2)
json.dump({"name":"Macropad Ember","vendorId":"0xFEED","productId":"0x3909","lighting":"vialrgb","customKeycodes":[{"name":n,"title":t,"shortName":n} for n,t in [("ADJ BRI","Knob changes brightness"),("ADJ MODE","Knob changes light effect"),("ADJ HUE","Knob changes colour"),("ADJ SPD","Knob changes effect speed"),("ADJ SAT","Knob changes saturation"),("ADJ +","Increase selected"),("ADJ -","Decrease selected")]+[(f"ACT {i}",f"Companion action {i}") for i in range(1,25)]],"matrix":{"rows":4,"cols":3},"layouts":{"keymap":[["0,0\n\n\n\n\n\n\n\n\ne","0,1\n\n\n\n\n\n\n\n\ne",{"x":0.25},"3,0"],[{"y":0.25},"0,0","0,1","0,2"],["1,0","1,1","1,2"],["2,0","2,1","2,2"]]}},open(K+'keymaps/vial/vial.json','w'),indent=2)
