onClipEvent(load){
   function say(what)
   {
      var _loc1_ = what;
      if(_loc1_ == Number(_loc1_))
      {
         _root.Localizer.Localize("_root.prompt.Text_Label","PromptNumber");
         if(_loc1_ > 0)
         {
            alert = "\r+" + _loc1_;
         }
         else
         {
            alert = "\n" + _loc1_;
         }
      }
      else
      {
         _root.Localizer.Localize("_root.prompt.Text_Label",_loc1_);
      }
      _alpha = 100;
      this.count = 0;
   }
   _alpha = 0;
}
