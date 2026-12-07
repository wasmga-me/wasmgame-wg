onClipEvent(keyDown){
   if(Key.isDown(32) && !_parent.pauseness)
   {
      if(_global.selectedness == "block3")
      {
         _parent.block2.selecta.gotoAndPlay(2);
         if(_parent.block3.selecta._currentframe < 30)
         {
            _parent.block3.selecta.gotoAndPlay(30);
         }
         _global.selectedness = "block2";
      }
      else if(_global.selectedness == "block2")
      {
         _parent.block3.selecta.gotoAndPlay(2);
         if(_parent.block2.selecta._currentframe < 30)
         {
            _parent.block2.selecta.gotoAndPlay(30);
         }
         _global.selectedness = "block3";
      }
   }
}
