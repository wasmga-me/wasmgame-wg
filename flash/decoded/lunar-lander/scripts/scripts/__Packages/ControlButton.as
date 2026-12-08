class ControlButton
{
   var _x;
   var _y;
   var buttonAction;
   var clip_mc;
   var label_txt;
   function ControlButton(buttonClip, buttonLabel, buttonAction)
   {
      this.clip_mc = buttonClip;
      if(this.clip_mc.label_txt == null)
      {
         trace("Error: Control Button Clip does not have label_txt.  Clip is " + this.clip_mc);
      }
      this.buttonAction = buttonAction;
      this.initialize();
   }
   function initialize()
   {
      var instanceRef = this;
      this.clip_mc.onRollOver = function()
      {
         var _loc2_ = new TextFormat();
         _loc2_.bold = true;
         this.label_txt.setTextFormat(_loc2_);
      };
      this.clip_mc.onRollOut = function()
      {
         var _loc2_ = new TextFormat();
         _loc2_.bold = false;
         this.label_txt.setTextFormat(_loc2_);
      };
      this.clip_mc.onPress = function()
      {
         this._x += 2;
         this._y += 2;
      };
      this.clip_mc.onRelease = function()
      {
         this._x -= 2;
         this._y -= 2;
         instanceRef.buttonAction();
      };
      this.clip_mc.onReleaseOutside = this.clip_mc.onRelease;
   }
}
