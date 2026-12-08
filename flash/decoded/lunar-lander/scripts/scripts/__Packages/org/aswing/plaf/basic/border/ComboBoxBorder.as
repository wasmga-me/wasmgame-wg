class org.aswing.plaf.basic.border.ComboBoxBorder extends org.aswing.border.BevelBorder implements org.aswing.plaf.UIResource
{
   var bevelType;
   static var instance;
   function ComboBoxBorder()
   {
      super(null,org.aswing.border.BevelBorder.LOWERED,org.aswing.UIManager.getColor("ComboBox.light"),org.aswing.UIManager.getColor("ComboBox.highlight"),org.aswing.UIManager.getColor("ComboBox.darkShadow"),org.aswing.UIManager.getColor("ComboBox.shadow"));
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.border.ComboBoxBorder();
      }
      return instance;
   }
   function paintBorderImp(c, g, b)
   {
      var _loc3_ = org.aswing.JComboBox(c);
      if(_loc3_.isEditable())
      {
         this.bevelType = org.aswing.border.BevelBorder.LOWERED;
      }
      else
      {
         this.bevelType = org.aswing.border.BevelBorder.RAISED;
      }
      super.paintBorderImp(c,g,b);
   }
}
