class org.aswing.JTextField extends org.aswing.JTextComponent
{
   var columns;
   var displayable;
   var fireActionEvent;
   var getInsets;
   var revalidate;
   var setName;
   var text;
   function JTextField(text, columns)
   {
      super();
      this.setName("JTextField");
      this.text = text != undefined ? text : "";
      this.setColumns(columns);
      this.updateUI();
      this.addEventListener(org.aswing.Component.ON_KEY_DOWN,this.__fireActionIfEnterKeyDown,this);
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.TextUI(org.aswing.UIManager.getUI(this)));
   }
   function getUIClassID()
   {
      return "TextFieldUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicTextFieldUI;
   }
   function setColumns(columns)
   {
      if(columns == undefined)
      {
         columns = 0;
      }
      if(columns < 0)
      {
         columns = 0;
      }
      if(this.columns != columns)
      {
         this.columns = columns;
         if(this.displayable)
         {
            this.revalidate();
         }
      }
   }
   function getColumns()
   {
      return this.columns;
   }
   function isAutoSize()
   {
      return this.columns == 0;
   }
   function addActionListener(fuc, obj)
   {
      return this.addEventListener(org.aswing.EventDispatcher.ON_ACT,fuc,obj);
   }
   function countPreferredSize()
   {
      var _loc3_;
      var _loc4_;
      var _loc5_;
      var _loc2_;
      if(this.columns > 0)
      {
         _loc3_ = this.getColumnWidth();
         _loc4_ = _loc3_ * this.columns + this.getWidthMargin();
         _loc5_ = this.getRowHeight() + this.getHeightMargin();
         _loc2_ = new org.aswing.geom.Dimension(_loc4_,_loc5_);
         return this.getInsets().getOutsideSize(_loc2_);
      }
      return this.getInsets().getOutsideSize(this.getTextFieldAutoSizedSize());
   }
   function __fireActionIfEnterKeyDown()
   {
      if(Key.getCode() == 13)
      {
         this.fireActionEvent();
      }
   }
}
