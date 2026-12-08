class org.aswing.ASTextExtent
{
   var ascent;
   var descent;
   var height;
   var textFieldHeight;
   var textFieldWidth;
   var width;
   function ASTextExtent(width, height, ascent, descent, textFieldWidth, textFieldHeight)
   {
      this.width = width;
      this.height = height;
      this.ascent = ascent;
      this.descent = descent;
      this.textFieldWidth = textFieldWidth;
      this.textFieldHeight = textFieldHeight;
   }
   function getWidth()
   {
      return this.width;
   }
   function getHeight()
   {
      return this.height;
   }
   function getAscent()
   {
      return this.ascent;
   }
   function getDescent()
   {
      return this.descent;
   }
   function getTextFieldWidth()
   {
      return this.textFieldWidth;
   }
   function getTextFieldHeight()
   {
      return this.textFieldHeight;
   }
   function toString()
   {
      var _loc2_ = "ASTextExtent[width:" + this.width + ", height:" + this.height + ", ascent:" + this.ascent + ", descent:" + this.descent + ", textFieldWidth:" + this.textFieldWidth + ", textFieldHeight:" + this.textFieldHeight + "]";
      return _loc2_;
   }
}
