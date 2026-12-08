class org.aswing.overflow.ToggleButtonModel extends org.aswing.DefaultButtonModel
{
   var fireStateChanged;
   var getGroup;
   var isEnabled;
   var isRollOver;
   var isSelected;
   var pressed;
   var released;
   function ToggleButtonModel()
   {
      super();
   }
   function setSelected(b)
   {
      var _loc3_ = this.getGroup();
      if(_loc3_ != null)
      {
         _loc3_.setSelected(this,b);
         b = _loc3_.isSelected(this);
      }
      super.setSelected(b);
   }
   function setReleased(b)
   {
      if(this.released == b || !this.isEnabled())
      {
         return undefined;
      }
      if(b && this.isRollOver())
      {
         this.setSelected(!this.isSelected());
      }
      this.released = b;
      if(this.released)
      {
         this.pressed = false;
      }
      this.fireStateChanged();
   }
}
