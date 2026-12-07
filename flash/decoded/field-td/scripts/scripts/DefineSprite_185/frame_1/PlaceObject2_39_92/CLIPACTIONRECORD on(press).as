on(press){
   if(msg.text == "MUTE")
   {
      _root.game.muted = true;
      msg.text = "UNMUTE";
   }
   else
   {
      _root.game.muted = false;
      msg.text = "MUTE";
   }
}
