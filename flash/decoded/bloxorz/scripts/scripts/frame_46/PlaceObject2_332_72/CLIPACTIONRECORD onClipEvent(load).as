onClipEvent(load){
   digit01 = Math.floor(_global.level * 0.1);
   digit02 = _global.level - digit01 * 10;
   digit1.gotoAndStop(digit01 + 1);
   digit2.gotoAndStop(digit02 + 1);
   digit2._x = digit01 != 1 ? digit1._x + 33 : digit1._x + 18;
   wideness = digit02 != 1 ? digit2._x + 33 : digit2._x + 18;
   _X = 270 - wideness * 0.5;
}
