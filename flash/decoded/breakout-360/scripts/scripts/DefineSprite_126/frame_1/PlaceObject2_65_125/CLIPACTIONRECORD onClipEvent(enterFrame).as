onClipEvent(enterFrame){
   if(_root.timer < getTimer())
   {
      if(3 < counter)
      {
         counter = 0;
      }
      counter += 1;
      credit = eval("credit" add counter);
      _root.timer = getTimer() + 6000;
   }
}
