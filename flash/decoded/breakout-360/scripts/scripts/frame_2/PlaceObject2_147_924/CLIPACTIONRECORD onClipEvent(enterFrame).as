onClipEvent(enterFrame){
   if(0 < bonus and _root.gotimer)
   {
      bonus = Math.floor((_root.initT - getTimer()) / 1000);
   }
}
