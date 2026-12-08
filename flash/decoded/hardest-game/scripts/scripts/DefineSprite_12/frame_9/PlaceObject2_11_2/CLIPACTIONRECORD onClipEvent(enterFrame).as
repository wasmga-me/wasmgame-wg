onClipEvent(enterFrame){
   if(clicked)
   {
      if(_root.loadBar._alpha > 0)
      {
         _root.loadBar._alpha -= 10;
         _root.loadText._alpha -= 10;
      }
      else
      {
         _root.gotoAndStop("introduction");
      }
   }
}
