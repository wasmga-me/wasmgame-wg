onClipEvent(enterFrame){
   if(Math.round(Math.random() * 30) == 1 && _root.wind != 0)
   {
      _root.hadep++;
      _root.haba.attachMovie("happa","ha" + _root.hadep,_root.hadep);
      _root.haba["ha" + _root.hadep]._x = - _root._x + Math.random() * 400;
      _root.haba["ha" + _root.hadep]._y = 265;
   }
}
